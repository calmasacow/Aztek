// The UV Editor's UV Toolkit (#108), the side panel as the reference has it, built in batches as the issue asks:
// Selection, Pinning, Select By Type, Soft Selection, Transform, Texel Density, Create, Cut and Sew, Unfold, Align and
// Snap, and Arrange and Layout.

#include "uveditor.h"
#include "host.h"
#include "icons.h"
#include "toolsettings.h"
#include "uv_icons.h"
#include "uvoptions.h"

#include <QAbstractScrollArea>
#include <QApplication>
#include <QButtonGroup>
#include <QKeySequence>
#include <QMenu>
#include <QUrl>
#include <QDesktopServices>
#include <QFileDialog>
#include <QFrame>
#include <QPainter>
#include <QPointer>
#include <QMenuBar>
#include <QCheckBox>
#include <QComboBox>
#include <QDoubleSpinBox>
#include <QFormLayout>
#include <QGridLayout>
#include <QHBoxLayout>
#include <QJsonArray>
#include <QLabel>
#include <QSignalBlocker>
#include <QToolBar>
#include <QInputDialog>
#include <QActionGroup>
#include <QFileInfo>
#include <QSpinBox>
#include <QDialogButtonBox>
#include <QDialog>
#include <QLineEdit>
#include <QListWidget>
#include <cmath>
#include <QMouseEvent>
#include <QPushButton>
#include <QRadioButton>
#include <QScrollArea>
#include <QScrollBar>
#include <QSplitter>
#include <QTimer>
#include <QToolButton>
#include <QToolTip>
#include <QVBoxLayout>

namespace az {

namespace {

void uv_init_float_opt(const char* name, double def) {
    exec_quiet("optionVar", QJsonObject{{"init", false}, {"category", "UV Editor.Transform"}, {"floatValue", QJsonArray{QString(name), def}}});
}

double uv_float_opt(const char* name, double def) {
    const QJsonValue v = ask("optionVar", QJsonObject{{"args", QJsonArray{QString(name)}}, {"query", true}});
    return v.isDouble() ? v.toDouble() : def;
}

bool uv_ctx_bool(const QString& ctx, const char* flag, bool def) {
    const QJsonValue v = ask(ctx, QJsonObject{{"args", QJsonArray{ctx}}, {"query", true}, {"queried", QJsonArray{QString(flag)}}});
    if (v.isBool()) return v.toBool();
    if (v.isDouble()) return v.toDouble() != 0.0;
    return def;
}

double uv_ctx_float(const QString& ctx, const char* flag, double def) {
    const QJsonValue v = ask(ctx, QJsonObject{{"args", QJsonArray{ctx}}, {"query", true}, {"queried", QJsonArray{QString(flag)}}});
    return v.isDouble() ? v.toDouble() : def;
}

void uv_set_ctx(const QString& ctx, const QJsonObject& flags) {
    QJsonObject call = flags;
    call["args"] = QJsonArray{ctx};
    call["edit"] = true;
    exec(ctx, call);
}

// Create PSD Network Options, as the reference's: the image, its size, the UV snapshot, and the selected mesh's
// material's attributes to paint, each a layer set with a psdFileTex in its place.
void create_psd_network(QWidget* parent) {
    QString shader;
    for (const QJsonValue& v : ask("ls", QJsonObject{{"selection", true}, {"objectsOnly", true}}).toArray()) {
        for (const QJsonValue& sh : ask("listRelatives", QJsonObject{{"args", QJsonArray{v}}, {"shapes", true}, {"fullPath", true}}).toArray()) {
            for (const QJsonValue& sg : ask("listConnections", QJsonObject{{"args", QJsonArray{sh}}, {"type", "shadingEngine"}}).toArray()) {
                const QJsonArray m = ask("listConnections", QJsonObject{{"args", QJsonArray{sg.toString() + ".surfaceShader"}}}).toArray();
                if (!m.isEmpty()) shader = m.first().toString();
                if (!shader.isEmpty()) break;
            }
            if (!shader.isEmpty()) break;
        }
        if (!shader.isEmpty()) break;
    }
    if (shader.isEmpty()) {
        log("// Warning: Create PSD Network: select a mesh with a material //", 4);
        return;
    }
    QDialog d(parent);
    d.setWindowTitle("Create PSD Network Options");
    auto* form = new QFormLayout(&d);
    auto* name = new QLineEdit(&d);
    const QString project = ask("workspace", QJsonObject{{"query", true}, {"queried", QJsonArray{"rootDirectory"}}}).toString();
    name->setText((project.isEmpty() ? QString() : project + "/sourceimages/") + shader + ".psd");
    auto* browse = new QPushButton("Browse...", &d);
    auto* row = new QHBoxLayout();
    row->addWidget(name, 1);
    row->addWidget(browse);
    QObject::connect(browse, &QPushButton::clicked, &d, [&d, name] {
        const QString f = QFileDialog::getSaveFileName(&d, "PSD File", name->text(), "Photoshop (*.psd)");
        if (!f.isEmpty()) name->setText(f.endsWith(".psd", Qt::CaseInsensitive) ? f : f + ".psd");
    });
    form->addRow("Image name:", row);
    auto* sx = new QComboBox(&d);
    auto* sy = new QComboBox(&d);
    for (QComboBox* b : {sx, sy}) {
        for (int s : {128, 256, 512, 1024, 2048, 4096}) b->addItem(QString::number(s), s);
        b->setCurrentIndex(3);
    }
    form->addRow("Size X (pixels):", sx);
    form->addRow("Size Y (pixels):", sy);
    auto* snap = new QCheckBox("Include UV snapshot", &d);
    snap->setChecked(true);
    form->addRow(snap);
    auto* list = new QListWidget(&d);
    list->setSelectionMode(QAbstractItemView::MultiSelection);
    struct A { const char* attr; const char* label; };
    for (A a : {A{"color", "Color"}, A{"transparency", "Transparency"}, A{"ambientColor", "Ambient Color"}, A{"incandescence", "Incandescence"},
                A{"normalCamera", "Bump Map"}, A{"diffuse", "Diffuse"}, A{"translucence", "Translucence"}, A{"specularColor", "Specular Color"},
                A{"reflectivity", "Reflectivity"}, A{"reflectedColor", "Reflected Color"}, A{"baseColor", "Base Color"}, A{"specularRoughness", "Specular Roughness"},
                A{"emissionColor", "Emission Color"}, A{"opacity", "Opacity"}}) {
        if (!ask("attributeQuery", QJsonObject{{"args", QJsonArray{a.attr}}, {"node", shader}, {"exists", true}}).toBool()) continue;
        auto* it = new QListWidgetItem(QString("%1 (%2)").arg(a.label, a.attr), list);
        it->setData(Qt::UserRole, QString(a.attr));
        if (QString(a.attr) == "color" || QString(a.attr) == "baseColor") it->setSelected(true);
    }
    form->addRow(QString("Attributes of %1:").arg(shader), list);
    auto* b = new QDialogButtonBox(&d);
    b->addButton("Create", QDialogButtonBox::AcceptRole);
    b->addButton(QDialogButtonBox::Close);
    QObject::connect(b, &QDialogButtonBox::accepted, &d, &QDialog::accept);
    QObject::connect(b, &QDialogButtonBox::rejected, &d, &QDialog::reject);
    form->addRow(b);
    if (d.exec() != QDialog::Accepted) return;
    QJsonArray attrs;
    for (QListWidgetItem* it : list->selectedItems()) attrs.append(it->data(Qt::UserRole).toString());
    if (attrs.isEmpty()) {
        log("// Warning: Create PSD Network: pick at least one attribute //", 4);
        return;
    }
    const QJsonValue r = exec("createPsdNetwork", QJsonObject{{"args", QJsonArray{shader}}, {"psdFileName", name->text()}, {"xResolution", sx->currentData().toInt()},
                                                             {"yResolution", sy->currentData().toInt()}, {"attributes", attrs}, {"uvSnapshot", snap->isChecked()}});
    if (r.isObject()) log(QString("// Result: %1 //").arg(r.toObject()["file"].toString()), 1);
    Host::get()->poke();
}

} // namespace


// Fields take the wheel only once clicked into, so scrolling the panel doesn't change them on the way past.
struct WheelOnlyWhenFocused : QObject {
    using QObject::QObject;
    bool eventFilter(QObject* o, QEvent* e) override {
        if (e->type() == QEvent::Wheel) {
            if (auto* w = qobject_cast<QWidget*>(o); w && !w->hasFocus()) {
                // The panel scrolls instead.
                for (QWidget* p = w->parentWidget(); p; p = p->parentWidget())
                    if (auto* area = qobject_cast<QAbstractScrollArea*>(p)) {
                        QCoreApplication::sendEvent(area->viewport(), e);
                        break;
                    }
                return true;
            }
        }
        return false;
    }
};

void no_stray_wheel(QWidget* w) {
    static WheelOnlyWhenFocused* filter = new WheelOnlyWhenFocused(qApp);
    w->setFocusPolicy(Qt::StrongFocus);
    w->installEventFilter(filter);
}

namespace {

QWidget* fold(QVBoxLayout* page, const QString& title, QWidget* parent, bool collapsed = false) {
    auto* head = new QToolButton(parent);
    head->setText(title);
    head->setCheckable(true);
    head->setChecked(!collapsed);
    head->setArrowType(collapsed ? Qt::RightArrow : Qt::DownArrow);
    head->setToolButtonStyle(Qt::ToolButtonTextBesideIcon);
    head->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
    head->setObjectName("uvTkSection");
    head->setProperty("uvFold", true);
    auto* body = new QWidget(parent);
    body->setVisible(!collapsed);
    QObject::connect(head, &QToolButton::toggled, body, [head, body](bool open) {
        body->setVisible(open);
        head->setArrowType(open ? Qt::DownArrow : Qt::RightArrow);
    });
    page->addWidget(head);
    page->addWidget(body);
    return body;
}

QDoubleSpinBox* number(double v, double lo, double hi, QWidget* parent) {
    auto* s = new QDoubleSpinBox(parent);
    s->setRange(lo, hi);
    s->setDecimals(4);
    s->setValue(v);
    s->setButtonSymbols(QAbstractSpinBox::NoButtons);
    no_stray_wheel(s);
    return s;
}

} // namespace

// Snap Together: the two UVs picked, one on each shell. The shell of the one listed second (by mesh, then number)
// moves so its UV lands on the other's; b_to_a moves the other one instead.
void UvEditor::snap_together(bool b_to_a) {
    const QJsonArray t = canvas_->targets();
    QJsonArray uvs;
    if (!t.isEmpty())
        for (const QJsonValue& x : ask("ls", QJsonObject{{"args", t}, {"flatten", true}}).toArray())
            if (x.toString().contains(".map[")) uvs.append(x);
    if (uvs.size() != 2) {
        log("// Warning: Snap Together: pick one UV on each of two shells //", 4);
        return;
    }
    exec("texSnapTogether", QJsonObject{{"args", uvs}, {"order", b_to_a ? "ba" : "ab"}});
    Host::get()->poke();
}

// Stitch Together: the reference's texMultiStitch on the open UV edges, in the chosen A-to-B / B-to-A order.
void UvEditor::stitch_together(bool b_to_a) {
    if (QJsonArray t = canvas_->targets(); t.isEmpty()) {
        // Fall back to the scene's selection, as the reference's open-edge check does.
        const QJsonArray sel = ask("ls", QJsonObject{{"selection", true}, {"flatten", true}}).toArray();
        if (sel.isEmpty()) {
            log("// Warning: Stitch Together: select the UV edges to stitch together //", 4);
            return;
        }
    }
    exec("optionVar", QJsonObject{{"intValue", QJsonArray{"uvTkStitchType", b_to_a ? 1 : 0}}});
    mel_action(QString("if (!`exists texMultiStitch`) source \"texMultiStitch\"; texMultiStitch %1;").arg(b_to_a ? 1 : 0));
    Host::get()->poke();
}

// Assign Checker Shader: a lambert with a checker on its colour on the selected meshes, made once and reused.
void UvEditor::assign_checker() {
    mel_action("if (!`objExists aztekUvChecker`) {"
               " shadingNode -asShader lambert -n aztekUvChecker;"
               " sets -renderable true -noSurfaceShader true -empty -n aztekUvCheckerSG;"
               " connectAttr -f aztekUvChecker.outColor aztekUvCheckerSG.surfaceShader;"
               " shadingNode -asTexture checker -n aztekUvCheckerMap;"
               " connectAttr -f aztekUvCheckerMap.outColor aztekUvChecker.color;"
               " setAttr aztekUvCheckerMap.repeatU 8; setAttr aztekUvCheckerMap.repeatV 8;"
               "}"
               " sets -e -forceElement aztekUvCheckerSG;");
    Host::get()->poke();
}

// Camera-based: planar through the camera of the view in use.
void UvEditor::camera_projection() {
    QString cam = ask("lookThru").toString();
    if (cam.isEmpty()) cam = "persp";
    run("polyProjection", {{"type", "planar"}, {"mapDirection", "c"}, {"camera", cam}});
    Host::get()->poke();
}

// Symmetrize: the UVs picked mirrored across the edge picked with them, onto the other side of the mesh.
void UvEditor::symmetrize() {
    const QJsonArray t = canvas_->targets();
    QJsonArray flat = t.isEmpty() ? QJsonArray() : ask("ls", QJsonObject{{"args", t}, {"flatten", true}}).toArray();
    if (flat.isEmpty()) flat = ask("ls", QJsonObject{{"selection", true}, {"flatten", true}}).toArray();
    QString edge;
    QJsonArray uvs;
    for (const QJsonValue& x : flat) {
        const QString n = x.toString();
        if (n.contains(".e[") && edge.isEmpty()) edge = n;
        else if (n.contains(".map[")) uvs.append(n);
    }
    if (edge.isEmpty() || uvs.isEmpty()) {
        log("// Warning: Symmetrize: pick the UVs to mirror and one edge on the mesh's line of symmetry //", 4);
        return;
    }
    exec("texSymmetrizeUVs", QJsonObject{{"args", uvs}, {"edge", edge}});
    Host::get()->poke();
}

// ---------------------------------------------------------------------------------------------------------------------
// Menus with option boxes, radio/check marks and section labels, as the reference draws them.

namespace {

class UvMoveIcons : public QWidget {
public:
    explicit UvMoveIcons(QWidget* parent = nullptr) : QWidget(parent) { setAttribute(Qt::WA_TransparentForMouseEvents); }
protected:
    void paintEvent(QPaintEvent*) override {
        QPainter p(this);
        // Corner brackets: 7x7, 2 px arms, reference grey.
        p.setRenderHint(QPainter::Antialiasing, false);
        const QColor br(131, 131, 131);
        p.fillRect(82, 11, 7, 2, br);
        p.fillRect(82, 11, 2, 7, br);
        p.fillRect(167, 11, 7, 2, br);
        p.fillRect(172, 11,2, 7, br);
        p.fillRect(82, 70, 2, 7, br);
        p.fillRect(82, 75, 7, 2, br);
        p.fillRect(172, 70, 2, 7, br);
        p.fillRect(167, 75, 7, 2, br);
        // Cardinal chevrons.
        p.setRenderHint(QPainter::Antialiasing, true);
        p.setBrush(Qt::NoBrush);
        p.setPen(QPen(QColor(189, 189, 189), 1.9, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.drawPolyline(QPolygonF({QPointF(121.5, 15.0), QPointF(127.5, 9.0), QPointF(133.5, 15.0)}));
        p.drawPolyline(QPolygonF({QPointF(121.5, 73.0), QPointF(127.5, 79.0), QPointF(133.5, 73.0)}));
        p.drawPolyline(QPolygonF({QPointF(86.0, 38.5), QPointF(80.5, 43.5), QPointF(86.0, 48.5)}));
        p.drawPolyline(QPolygonF({QPointF(171.0, 38.5), QPointF(176.5, 43.5), QPointF(171.0, 48.5)}));
        // Preset dropdown triangle; the Step Snap selector draws its own.
        p.setPen(Qt::NoPen);
        p.setBrush(QColor(158, 158, 158));
        p.drawPolygon(QPolygonF({QPointF(103.0, 41.0), QPointF(110.0, 41.0), QPointF(106.5, 45.2)}));
    }
};

class UvCheckBox : public QCheckBox {
public:
    explicit UvCheckBox(const QString& text, QWidget* parent = nullptr) : QCheckBox(text, parent) {}
protected:
    void paintEvent(QPaintEvent*) override {
        QPainter p(this);
        p.setRenderHint(QPainter::Antialiasing, false);
        const QRect box(0, (height() - 13) / 2, 13, 13);
        p.fillRect(box, QColor(0, 0, 0));
        p.setPen(QPen(QColor(38, 38, 38), 1));
        p.drawRect(box.adjusted(0, 0, -1, -1));
        if (isChecked()) {
            p.setPen(QPen(QColor(255, 255, 255), 2));
            p.drawLine(box.left() + 3, box.top() + 6, box.left() + 5, box.top() + 9);
            p.drawLine(box.left() + 5, box.top() + 9, box.left() + 10, box.top() + 3);
        }
        p.setPen(QColor(208, 208, 208));
        p.drawText(QRect(box.right() + 7, 0, width() - box.right() - 7, height()), Qt::AlignVCenter | Qt::AlignLeft, text());
    }
};

// The little dropdown triangle of a Step Snap selector, as the reference draws it beside the On/Off field.
class UvStepSnapButton : public QToolButton {
public:
    explicit UvStepSnapButton(QWidget* parent = nullptr) : QToolButton(parent) {}
protected:
    void paintEvent(QPaintEvent* e) override {
        QToolButton::paintEvent(e);
        QPainter p(this);
        p.setRenderHint(QPainter::Antialiasing, false);
        p.setPen(Qt::NoPen);
        p.setBrush(QColor(158, 158, 158));
        p.drawPolygon(QPolygonF({QPointF(5.0, 8.0), QPointF(12.0, 8.0), QPointF(8.5, 12.2)}));
    }
};

// One Step Snap row's selector: the dropdown triangle on the left and the read-only On/Off field beside it.
class UvStepSnapSelector : public QWidget {
public:
    UvStepSnapSelector(QWidget* parent, const QString& toggleName, const QString& modeName, const QString& tip) : QWidget(parent) {
        setFixedSize(78, 20);
        toggle_ = new UvStepSnapButton(this);
        toggle_->setObjectName(toggleName);
        toggle_->setGeometry(0, 0, 16, 20);
        toggle_->setAutoRaise(true);
        toggle_->setFocusPolicy(Qt::NoFocus);
        toggle_->setStyleSheet("QToolButton { border: none; background: transparent; } QToolButton::menu-indicator { image: none; }");
        toggle_->setToolTip(tip);
        mode_ = new QLineEdit(this);
        mode_->setObjectName(modeName);
        mode_->setReadOnly(true);
        mode_->setFocusPolicy(Qt::NoFocus);
        mode_->setAlignment(Qt::AlignLeft | Qt::AlignVCenter);
        mode_->setGeometry(20, 1, 58, 18);
        mode_->setStyleSheet("QLineEdit { background: #404040; color: #d0d0d0; border: none; border-radius: 1px; padding-left: 3px; }");
        mode_->setText("Off");
    }
    QToolButton* toggle() const { return toggle_; }
    QLineEdit* mode() const { return mode_; }
private:
    QToolButton* toggle_ = nullptr;
    QLineEdit* mode_ = nullptr;
};

class UvShiftToolButton : public QToolButton {
public:
    explicit UvShiftToolButton(QWidget* parent = nullptr) : QToolButton(parent) {}
    std::function<void()> shift_fn;
protected:
    void mouseReleaseEvent(QMouseEvent* e) override {
        if (shift_fn && e->button() == Qt::LeftButton && (e->modifiers() & Qt::ShiftModifier)) {
            {
                QSignalBlocker hold(this);
                QToolButton::mouseReleaseEvent(e);
            }
            setDown(false);
            shift_fn();
            e->accept();
            return;
        }
        QToolButton::mouseReleaseEvent(e);
    }
};

class UvAction : public QAction {
public:
    UvAction(const QString& text, QObject* parent) : QAction(text, parent) {}
    std::function<void()> option_fn;
};

class UvMenu : public QMenu {
public:
    explicit UvMenu(const QString& title, QWidget* parent = nullptr) : QMenu(title, parent) { setToolTipsVisible(true); setMouseTracking(true); }
    explicit UvMenu(QWidget* parent = nullptr) : QMenu(parent) { setToolTipsVisible(true); setMouseTracking(true); }
    static QRectF option_box(const QRect& r) {
        return QRectF(r.right() - 21, r.center().y() - 4.5, 9, 9);
    }
protected:
    void paintEvent(QPaintEvent* e) override {
        QMenu::paintEvent(e);
        QPainter p(this);
        for (QAction* a : actions()) {
            if (!a->property("optionBox").toBool() || !a->isVisible()) continue;
            QRect r = actionGeometry(a);
            if (!r.isValid() || r.isEmpty()) continue;
            const bool optionOn = a->isEnabled() && a->property("optionEnabled").toBool();
            const QColor c = optionOn ? palette().color(QPalette::Text) : palette().color(QPalette::Disabled, QPalette::Text);
            const QRectF box = option_box(r);
            p.setPen(QPen(c, 1.1));
            p.setBrush(palette().color(QPalette::Window).lighter(112));
            p.drawRect(box);
        }
    }
    void mouseMoveEvent(QMouseEvent* e) override {
        QMenu::mouseMoveEvent(e);
        bool over = false;
        for (QAction* a : actions()) {
            if (!a->property("optionBox").toBool() || !a->isVisible() || a->menu()) continue;
            const QRect r = actionGeometry(a);
            if (!r.isValid() || r.isEmpty()) continue;
            if (!option_box(r).adjusted(-4, -5, 4, 5).contains(e->position())) continue;
            const bool available = a->isEnabled() && a->property("optionEnabled").toBool();
            if (!available) {
                const QString tip = a->property("optionTip").toString().isEmpty() ? QStringLiteral("Not implemented yet") : a->property("optionTip").toString();
                QToolTip::showText(e->globalPosition().toPoint(), tip, this);
                option_tip_shown_ = true;
                over = true;
            }
            break;
        }
        if (!over && option_tip_shown_) {
            QToolTip::hideText();
            option_tip_shown_ = false;
        }
    }
    void leaveEvent(QEvent* e) override {
        if (option_tip_shown_) {
            QToolTip::hideText();
            option_tip_shown_ = false;
        }
        QMenu::leaveEvent(e);
    }
    void mouseReleaseEvent(QMouseEvent* e) override {
        for (QAction* a : actions()) {
            if (!a->property("optionBox").toBool() || !a->isVisible() || a->menu()) continue;
            const QRect r = actionGeometry(a);
            if (!r.isValid() || r.isEmpty()) continue;
            if (!option_box(r).adjusted(-4, -5, 4, 5).contains(e->position())) continue;
            const bool available = a->isEnabled() && a->property("optionEnabled").toBool();
            if (available) {
                auto fn = uv_menu_option_action(a);
                if (fn) {
                    close();
                    fn();
                }
            } else {
                const QString tip = a->property("optionTip").toString().isEmpty() ? QStringLiteral("Not implemented yet") : a->property("optionTip").toString();
                QToolTip::showText(e->globalPosition().toPoint(), tip, this);
            }
            e->accept();
            return;
        }
        QMenu::mouseReleaseEvent(e);
    }
private:
    bool option_tip_shown_ = false;
};

class UvSetHandle : public QWidget {
public:
    explicit UvSetHandle(QWidget* parent = nullptr) : QWidget(parent) { setFixedWidth(8); }
protected:
    void paintEvent(QPaintEvent*) override {
        QPainter p(this);
        p.setRenderHint(QPainter::Antialiasing, false);
        p.setPen(Qt::NoPen);
        p.setBrush(QColor(120, 120, 120));
        const int y0 = (height() - 70) / 2;
        for (int y = qMax(0, y0); y < qMin(height(), y0 + 70); y += 4)
            p.drawRect(3, y, 1, 1);
    }
};

class UvSetsPane : public QWidget {
public:
    explicit UvSetsPane(QWidget* parent = nullptr) : QWidget(parent) {
        auto* lay = new QVBoxLayout(this);
        lay->setContentsMargins(0, 0, 0, 0);
        lay->setSpacing(0);
        title_ = new QLabel("UV Sets", this);
        title_->setObjectName("uvTkUVSetsTitle");
        title_->setFixedHeight(26);
        title_->setStyleSheet("QLabel { background: #3c3c3c; color: #d6d6d6; padding-left: 8px; font-weight: bold; }");
        lay->addWidget(title_);
        body_ = new QWidget(this);
        lay->addWidget(body_, 1);
    }
    QWidget* body() const { return body_; }
    QSize minimumSizeHint() const override { return QSize(0, 26); }
    QSize sizeHint() const override { return QSize(289, 330); }
protected:
    void resizeEvent(QResizeEvent* e) override {
        QWidget::resizeEvent(e);
        body_->setVisible(height() > 32);
    }
private:
    QLabel* title_ = nullptr;
    QWidget* body_ = nullptr;
};

UvMenu* uv_sub_menu(QMenu* parent, const QString& title) {
    auto* m = new UvMenu(title, parent);
    parent->addMenu(m);
    return m;
}

void uv_section(QMenu* m, const QString& text) {
    QAction* a = m->addAction(text);
    a->setEnabled(false);
    QFont f = m->font();
    f.setItalic(true);
    f.setPointSizeF(qMax(7.0, f.pointSizeF() - 1.0));
    a->setFont(f);
    a->setProperty("section", true);
}

UvAction* uv_make_action(QMenu* m, const QString& text) {
    auto* a = new UvAction(text, m);
    m->addAction(a);
    return a;
}

void uv_set_option(UvAction* a, bool option_box, std::function<void()> option_fn = {}) {
    if (!option_box) return;
    a->setProperty("optionBox", true);
    if (option_fn) {
        a->option_fn = std::move(option_fn);
        a->setProperty("optionEnabled", true);
        a->setProperty("optionTip", QStringLiteral("Options"));
    } else {
        a->setProperty("optionEnabled", false);
        a->setProperty("optionTip", QStringLiteral("Not implemented yet"));
    }
}

QAction* uv_action(QMenu* m, const QString& text, std::function<void()> fn, const QString& shortcut = {}, bool option_box = false, const QString& tip = {}, std::function<void()> option_fn = {}) {
    UvAction* a = uv_make_action(m, text);
    if (!shortcut.isEmpty()) a->setShortcut(QKeySequence(shortcut));
    if (!tip.isEmpty()) { a->setToolTip(tip); a->setStatusTip(tip); }
    uv_set_option(a, option_box, std::move(option_fn));
    if (fn) QObject::connect(a, &QAction::triggered, m, [fn = std::move(fn)] { fn(); });
    return a;
}

QAction* uv_check(QMenu* m, const QString& text, bool checked, std::function<void(bool)> fn, const QString& shortcut = {}, bool option_box = false, const QString& tip = {}) {
    UvAction* a = uv_make_action(m, text);
    a->setCheckable(true);
    a->setChecked(checked);
    if (!shortcut.isEmpty()) a->setShortcut(QKeySequence(shortcut));
    if (!tip.isEmpty()) { a->setToolTip(tip); a->setStatusTip(tip); }
    uv_set_option(a, option_box);
    if (fn) QObject::connect(a, &QAction::toggled, m, [fn = std::move(fn)](bool on) { fn(on); });
    return a;
}

QAction* uv_radio(QMenu* m, QActionGroup* g, const QString& text, bool checked, std::function<void(bool)> fn, const QString& shortcut = {}, bool option_box = false) {
    QAction* a = uv_check(m, text, checked, std::move(fn), shortcut, option_box);
    if (g) g->addAction(a);
    return a;
}

QAction* uv_unavailable(QMenu* m, const QString& text, bool option_box = false, int check = 0, const QString& shortcut = {}, QActionGroup* group = nullptr) {
    UvAction* a = uv_make_action(m, text);
    a->setEnabled(false);
    a->setToolTip("Not implemented yet");
    a->setStatusTip("Not implemented yet");
    uv_set_option(a, option_box);
    if (option_box) a->setProperty("optionEnabled", false);
    if (!shortcut.isEmpty()) a->setShortcut(QKeySequence(shortcut));
    if (check != 0) {
        a->setCheckable(true);
        a->setChecked(check == 2);
        if (group) group->addAction(a);
    }
    return a;
}

void set_auto_load_textures(bool on) {
    mel_action("if (!`exists \"textureWindowToggleAutoLoadTextures\"`) source \"texturePanel\";");
    mel_action(QString("textureWindowToggleAutoLoadTextures %1;").arg(on ? 1 : 0));
    exec_quiet("optionVar", QJsonObject{{"intValue", QJsonArray{"textureWindowAutoLoadTextures", on ? 1 : 0}}});
}

// Shared Measure calculation for Arrange and Layout and Image > Measure Pixel Distance.
QString uv_measure_result(UvCanvas* canvas, int mode, QString* error = nullptr) {
    auto fail_msg = [&](const QString& msg) {
        if (error) *error = msg;
        return QString();
    };
    const QJsonArray targets = canvas->targets();
    const auto expand_runs = [](const QJsonArray& runs) {
        QStringList out;
        for (const QJsonValue& x : runs) {
            const QString name = x.toString();
            if (!name.contains(".map[")) continue;
            const int open = name.indexOf('['), close = name.indexOf(']', open);
            if (open < 0 || close < 0) continue;
            const QString head = name.left(open + 1);
            const QString inside = name.mid(open + 1, close - open - 1);
            const QStringList parts = inside.split(':');
            if (parts.size() == 2) {
                bool ok1 = false, ok2 = false;
                const int a = parts[0].toInt(&ok1), b = parts[1].toInt(&ok2);
                if (ok1 && ok2) {
                    const int lo = qMin(a, b), hi = qMax(a, b);
                    for (int i = lo; i <= hi; ++i) out << QString("%1%2]").arg(head).arg(i);
                    continue;
                }
            }
            out << name;
        }
        return out;
    };
    QStringList uvs = expand_runs(targets);
    if (uvs.isEmpty())
        uvs = expand_runs(ask("ls", QJsonObject{{"selection", true}, {"flatten", true}}).toArray());
    if (mode == 3) {
        if (uvs.size() != 2) return fail_msg("Select two UVs to measure the angle.");
        const QJsonArray p = ask("polyEditUV", QJsonObject{{"args", QJsonArray{uvs.at(0)}}, {"query", true}}).toArray();
        const QJsonArray q = ask("polyEditUV", QJsonObject{{"args", QJsonArray{uvs.at(1)}}, {"query", true}}).toArray();
        if (p.size() < 2 || q.size() < 2) return fail_msg("Could not read the selected UVs.");
        double du, dv;
        if (p[0].toDouble() >= q[0].toDouble()) {
            du = p[0].toDouble() - q[0].toDouble();
            dv = p[1].toDouble() - q[1].toDouble();
        } else {
            du = q[0].toDouble() - p[0].toDouble();
            dv = q[1].toDouble() - p[1].toDouble();
        }
        return QString::number(std::atan2(dv, du) * 180.0 / M_PI, 'f', 4) + QString::fromUtf8("\u00b0");
    }
    if (uvs.size() < 2) return fail_msg("Select at least two UVs to measure.");
    QJsonObject call{{"boundingBoxComponent2d", true}};
    if (!targets.isEmpty()) call["args"] = targets;
    const QJsonArray box = ask("polyEvaluate", call).toArray();
    double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    if (box.size() == 2 && box[0].isArray() && box[1].isArray()) {
        const QJsonArray ub = box[0].toArray(), vb = box[1].toArray();
        if (ub.size() >= 2 && vb.size() >= 2) {
            u0 = ub[0].toDouble(); u1 = ub[1].toDouble();
            v0 = vb[0].toDouble(); v1 = vb[1].toDouble();
        }
    } else if (box.size() >= 4) {
        u0 = box[0].toDouble(); u1 = box[1].toDouble();
        v0 = box[2].toDouble(); v1 = box[3].toDouble();
    } else {
        return fail_msg("Could not read the selected UVs.");
    }
    const double du = std::abs(u1 - u0), dv = std::abs(v1 - v0);
    if (mode == 0) return QString::number(std::floor(du * 10000.0 + 0.5) / 10000.0, 'f', 4);
    if (mode == 1) return QString::number(std::floor(dv * 10000.0 + 0.5) / 10000.0, 'f', 4);
    const QSize sz = canvas->image_size();
    if (!sz.isEmpty() && sz.width() > 0 && sz.height() > 0)
        return QString::number(std::hypot(du * sz.width(), dv * sz.height()), 'f', 2);
    const double dist = std::hypot(du, dv);
    QStringList parts;
    for (int px : {512, 1024, 2048, 4096})
        parts << QString("%1: %2").arg(px).arg(dist * px, 0, 'f', 2);
    return parts.join("  ");
}

} // namespace

void uv_measure_pixel_distance(UvCanvas* canvas) {
    QString err;
    const QString out = uv_measure_result(canvas, 2, &err);
    if (!err.isEmpty()) {
        log(QString("// Warning: Measure Pixel Distance: %1 //").arg(err), 4);
        return;
    }
    const QSize sz = canvas->image_size();
    if (!sz.isEmpty())
        log(QString("// Result: %1 pixels (%2 x %3 image) //").arg(out).arg(sz.width()).arg(sz.height()), 0);
    else
        log(QString("// Result: %1 //").arg(out), 0);
}

std::function<void()> uv_menu_option_action(QAction* action) {
    if (auto* a = dynamic_cast<UvAction*>(action)) return a->option_fn;
    return {};
}

QWidget* UvEditor::build_menu_bar() {
    auto* bar = new QMenuBar(this);
    bar->setNativeMenuBar(false);
    bar->setStyleSheet("QMenuBar { background: #444444; color: #d6d6d6; border: none; } QMenuBar::item { background: transparent; padding: 2px 7px; } QMenuBar::item:selected { background: #5285a6; }");
    menu_bar_ = bar;
    auto menu = [this, bar](const QString& title) {
        auto* m = new UvMenu(title, this);
        bar->addMenu(m);
        return m;
    };
    auto cmd = [this](const QString& c, const QJsonObject& call = QJsonObject()) {
        return [this, c, call] {
            run(c, call);
            Host::get()->poke();
        };
    };
    auto meshes = [this] {
        QJsonArray out;
        for (const QString& m : canvas_->mesh_paths()) out.append(m);
        return out;
    };
    auto mappingOptions = [this](const QString& kind) {
        QPointer<UvEditor> self(this);
        auto runner = [self](const QString& c, const QJsonObject& call) {
            if (!self) return;
            self->run(c, call);
            Host::get()->poke();
        };
        return [this, kind, runner] { open_uv_mapping_options(this, kind, QPoint(), runner); };
    };

    // ---------------- Edit ----------------
    UvMenu* edit = menu("Edit");
    uv_action(edit, "Copy", cmd("polyClipboard", QJsonObject{{"copy", true}, {"uv", true}}), "Ctrl+C", false,
              "Copy the selected UVs");
    uv_action(edit, "Paste", cmd("polyClipboard", QJsonObject{{"paste", true}, {"uv", true}}), "Ctrl+V", false,
              "Paste UVs onto the selected faces");
    uv_action(edit, "Delete", cmd("polyMapDel"), "Del", false, "Delete the selected UVs");
    uv_section(edit, "Pinning");
    auto add_pin_action = [this](QMenu* menu, const QString& label, const QString& role, std::function<void()> fn,
                                 bool option, const QString& tip, std::function<void()> option_fn = {}) {
        QAction* a = uv_action(menu, label, std::move(fn), {}, option, tip, std::move(option_fn));
        a->setCheckable(true);
        a->setProperty("uvPinRole", role);
        a->setObjectName(QString("uvPinMenu_%1_%2").arg(menu->title(), role));
        return a;
    };
    add_pin_action(edit, "Pin Selection", "pin", cmd("polyPinUV", QJsonObject{{"value", 1.0}}), true,
                   "Lock the selected UVs so they do not move", [this] { show_pin_options(); });
    add_pin_action(edit, "Invert Pinning", "invert", cmd("polyPinUV", QJsonObject{{"value", 1.0}, {"unpinned", true}}), false,
                   "Invert the pinning of the selected UVs");
    add_pin_action(edit, "Unpin Selection", "unpin", cmd("polyPinUV", QJsonObject{{"value", 0.0}}), false, "Unpin the selected UVs");
    add_pin_action(edit, "Unpin All", "unpinAll", [meshes] {
        const QJsonArray m = meshes();
        if (!m.isEmpty()) exec("polyPinUV", QJsonObject{{"args", m}, {"operation", 2}});
        Host::get()->poke();
    }, false, "Unpin all UVs of the selected objects");
    uv_section(edit, "Reset Settings");
    uv_action(edit, "Reset UV Editor UI", [this] { reset_ui(); }, {}, false, "Reset the UV Editor display and layout to the defaults");

    // ---------------- Create ----------------
    UvMenu* create = menu("Create");
    uv_section(create, "UV Mapping");
    uv_check(create, "Assign Checker Shader", false, [this](bool on) { if (on) assign_checker(); }, {}, false,
             "Assign a checker lambert to the selected meshes");
    create->addSeparator();
    uv_action(create, "Automatic", cmd("polyAutoProjection"), {}, true, "Automatic UV projection", mappingOptions("auto"));
    uv_action(create, "Camera-based", [this] { camera_projection(); }, {}, true, "Planar projection through the camera", mappingOptions("camera"));
    uv_action(create, "Normal-based", cmd("polyProjection", QJsonObject{{"type", "planar"}, {"mapDirection", "n"}}), {}, true,
              "Planar projection along the face normals", mappingOptions("normal"));
    create->addSeparator();
    uv_action(create, "Cylindrical", cmd("polyProjection", QJsonObject{{"type", "cylindrical"}}), {}, true, "Cylindrical projection", mappingOptions("cylindrical"));
    uv_action(create, "Planar", cmd("polyProjection", QJsonObject{{"type", "planar"}, {"mapDirection", "b"}}), {}, true, "Planar projection", mappingOptions("planar"));
    uv_action(create, "Spherical", cmd("polyProjection", QJsonObject{{"type", "spherical"}}), {}, true, "Spherical projection", mappingOptions("spherical"));
    create->addSeparator();
    uv_action(create, "Best Plane", cmd("polyProjection", QJsonObject{{"type", "planar"}, {"mapDirection", "b"}}), {}, false,
              "Project along the best fitting plane");
    uv_action(create, "Contour Stretch", cmd("polyContourProjection"), {}, true, "Contour stretch projection", mappingOptions("contour"));

    // ---------------- Select ----------------
    UvMenu* select = menu("Select");
    uv_action(select, "All", [this] { canvas_->select_all_uvs(false); }, "Ctrl+Shift+A", false, "Select all UVs");
    uv_action(select, "Clear", [this] { canvas_->clear_uv_selection(); }, {}, false, "Clear the UV selection");
    uv_action(select, "Inverse", [this] { canvas_->select_all_uvs(true); }, "Ctrl+Shift+I", false, "Invert the UV selection");
    select->addSeparator();
    UvMenu* comps = uv_sub_menu(select, "Components");
    for (auto [label, mode, shortcut] : {std::tuple{"Vertex", "vertex", "F9"}, std::tuple{"Edge", "edge", "F10"},
                                         std::tuple{"Face", "face", "F11"}, std::tuple{"UV", "uv", "F12"},
                                         std::tuple{"UV Shell", "shell", "Alt+F12"}}) {
        const QString m = mode;
        QAction* a = uv_action(comps, label, [this, m] { canvas_->set_mode(m); Host::get()->poke(); }, shortcut);
        if (m == "vertex") a->setIcon(uv_icon("tk_vertex", 16));
        else if (m == "edge") a->setIcon(uv_icon("tk_edge", 16));
        else if (m == "face") a->setIcon(uv_icon("tk_face", 16));
        else if (m == "uv") a->setIcon(uv_icon("tk_uv", 16));
        else a->setIcon(uv_icon("tk_uv_shell", 16));
    }
    select->addSeparator();
    auto pick = [this, meshes](const QString& type, const QString& mode) {
        return [this, meshes, type, mode] {
            const QJsonArray m = meshes();
            if (m.isEmpty()) return;
            const QJsonArray got = ask("texSelectByType", QJsonObject{{"args", m}, {"type", type}}).toArray();
            exec("select", got.isEmpty() ? QJsonObject{{"args", m}} : QJsonObject{{"args", got}});
            canvas_->set_mode(mode);
            Host::get()->poke();
        };
    };
    auto overlap = [this, meshes](bool over) {
        return [this, meshes, over] {
            const QJsonArray m = meshes();
            if (m.isEmpty()) return;
            const QJsonArray got = ask("polyUVOverlap", QJsonObject{{"args", m}, {over ? "overlappingComponents" : "nonOverlappingComponents", true}}).toArray();
            exec("select", got.isEmpty() ? QJsonObject{{"args", m}} : QJsonObject{{"args", got}});
            canvas_->set_mode("face");
            Host::get()->poke();
        };
    };
    uv_action(select, "Back-Facing", pick("backFacing", "face"), {}, false, "Select back-facing UV components");
    uv_action(select, "Front-Facing", pick("frontFacing", "face"), {}, false, "Select front-facing UV components");
    uv_action(select, "Overlapping", overlap(true), {}, false, "Select overlapping UV components");
    uv_action(select, "Non-Overlapping", overlap(false), {}, false, "Select non-overlapping UV components");
    uv_action(select, "Texture Borders", pick("textureBorders", "uv"), {}, false, "Select texture border UVs");
    uv_action(select, "Unmapped Faces", pick("unmapped", "face"), {}, false, "Select unmapped faces");
    select->addSeparator();
    uv_action(select, "Shortest Edge Path Tool", [this] { canvas_->set_tool("path"); }, {}, false, "Select the shortest edge path");
    select->addSeparator();
    uv_action(select, "Grow", [] { exec("growSelection"); Host::get()->poke(); }, ">", false, "Grow the selection");
    uv_action(select, "Grow Along Loop", [] { exec("growSelection", QJsonObject{{"alongLoop", true}}); Host::get()->poke(); },
              "Ctrl+>", false, "Grow the selection along edge loops");
    uv_action(select, "Shrink", [] { exec("shrinkSelection"); Host::get()->poke(); }, "<", false, "Shrink the selection");
    uv_action(select, "Shrink Along Loop", [] { exec("shrinkSelection", QJsonObject{{"alongLoop", true}}); Host::get()->poke(); },
              "Ctrl+<", false, "Shrink the selection along edge loops");
    select->addSeparator();
    UvMenu* filter = uv_sub_menu(select, "Filter Selection");
    // Filter Selection narrows the picked UVs or faces to those of a kind, as Select By Type finds them anew.
    auto narrow = [this, meshes](const QString& type) {
        return [this, meshes, type] {
            const QJsonArray m = meshes();
            if (m.isEmpty()) return;
            QSet<QString> of;
            const QJsonArray picked = ask("texSelectByType", QJsonObject{{"args", m}, {"type", type}}).toArray();
            const QJsonArray pickedFlat = ask("ls", QJsonObject{{"args", picked}, {"flatten", true}}).toArray();
            for (const QJsonValue& v : pickedFlat) of.insert(v.toString());
            QJsonArray keep;
            for (const QJsonValue& v : ask("ls", QJsonObject{{"selection", true}, {"flatten", true}}).toArray())
                if (of.contains(v.toString())) keep.append(v);
            exec("select", keep.isEmpty() ? QJsonObject{{"args", m}} : QJsonObject{{"args", keep}});
            Host::get()->poke();
        };
    };
    uv_action(filter, "Back-Facing", narrow("backFacing"), {}, false, "Narrow the selection to back-facing components");
    uv_action(filter, "Front-Facing", narrow("frontFacing"), {}, false, "Narrow the selection to front-facing components");
    uv_action(filter, "Texture Borders", narrow("textureBorders"), {}, false, "Narrow the selection to texture border UVs");
    uv_action(filter, "Unmapped", narrow("unmapped"), {}, false, "Narrow the selection to unmapped faces");
    uv_unavailable(filter, "Faces of Selected Images", false, 1);
    uv_unavailable(filter, "Connected Faces", false, 1);
    uv_unavailable(filter, "Contained Faces", false, 1);
    UvMenu* convert = uv_sub_menu(select, "Convert Selection");
    auto to_component = [](const QString& to) {
        return [to] { exec("convertSelection", QJsonObject{{"args", QJsonArray{to}}}); Host::get()->poke(); };
    };
    uv_action(convert, "To Vertices", to_component("vertex"), "Ctrl+F9");
    uv_unavailable(convert, "To Vertex Perimeter");
    convert->addSeparator();
    uv_action(convert, "To Edges", to_component("edge"), "Ctrl+F10");
    uv_unavailable(convert, "To Edge Loop");
    uv_unavailable(convert, "To Edge Ring");
    uv_unavailable(convert, "To Contained Edges");
    uv_unavailable(convert, "To Edge Perimeter");
    convert->addSeparator();
    uv_action(convert, "To Faces", to_component("face"), "Ctrl+F11");
    uv_unavailable(convert, "To Face Path");
    uv_unavailable(convert, "To Connected Faces");
    uv_unavailable(convert, "To Contained Faces");
    uv_unavailable(convert, "To Face Perimeter");
    convert->addSeparator();
    uv_action(convert, "To UVs", to_component("uv"), "Ctrl+F12");
    uv_action(convert, "To UV Shell", [] { mel_action("polySelectBorderShell 0;"); Host::get()->poke(); }, {}, false,
              "Convert the selection to the UV shells containing it");
    uv_action(convert, "To UV Shell Border", [] { mel_action("polySelectBorderShell 1;"); Host::get()->poke(); }, {}, false,
              "Convert the selection to the UV shell borders containing it");
    uv_unavailable(convert, "To UV Perimeter");
    uv_unavailable(convert, "To UV Edge Loop");

    // ---------------- Cut/Sew ----------------
    UvMenu* sew = menu("Cut/Sew");
    uv_action(sew, "Auto Seams", cmd("u3dAutoSeam", QJsonObject{{"splitShells", 0.5}}), {}, true,
              "Automatically select and cut seams for the selected objects or shells", mappingOptions("autoseam"));
    sew->addSeparator();
    uv_action(sew, "Create UV Shell", cmd("texCreateShell"), "Ctrl+Shift+X", false, "Create a UV shell along the selected border");
    uv_action(sew, "Create Shell (Grid)", cmd("texCreateShell", QJsonObject{{"grid", true}}), {}, false,
              "Create a UV shell and lay it out as a grid");
    sew->addSeparator();
    uv_action(sew, "Cut", cmd("polyMapCut"), "Shift+X", false, "Cut UVs along the selected edges");
    uv_action(sew, "Sew", cmd("polyMapSew"), "Shift+S", false, "Sew UVs along the selected edges");
    uv_action(sew, "Split", [this] { canvas_->split_selected(); }, {}, false,
              "Separate the selected UVs along their connected edges");
    sew->addSeparator();
    uv_action(sew, "Merge", cmd("polyMergeUV", QJsonObject{{"distance", 0.01}}), {}, true, "Merge UVs within a distance");
    uv_action(sew, "Move and Sew", cmd("polyMapSewMove"), {}, true, "Merge and move UV shells together");
    uv_action(sew, "Stitch Together", [this] {
        const int type = ask("optionVar", QJsonObject{{"args", QJsonArray{"uvTkStitchType"}}, {"query", true}}).toInt();
        stitch_together(type == 1);
    }, {}, true, "Stitch neighboring UV shells together");

    // ---------------- Modify ----------------
    UvMenu* modify = menu("Modify");
    uv_action(modify, "Align", cmd("texAlignShells", QJsonObject{{"alignTo", "left"}}), {}, true, "Align the selected UVs");
    uv_action(modify, "Cycle", cmd("polyRotateUVsByVertex"), {}, false, "Rotate the U and V values of the selected faces");
    uv_action(modify, "Distribute UVs", cmd("texDistributeUVs", QJsonObject{{"direction", "u"}}), {}, true,
              "Distribute the selected UVs evenly along U or V");
    uv_action(modify, "Flip", cmd("polyFlipUV", QJsonObject{{"flipType", 0}}), {}, true, "Flip the selected UVs");
    uv_action(modify, "Linear Align", cmd("texLinearAlignUVs"), {}, false, "Align UVs or UV shells along a common linear path");
    uv_action(modify, "Match Grid", cmd("texMatchGrid", QJsonObject{{"gridU", 16.0}, {"gridV", 16.0}}), {}, true,
              "Move the selected UVs to the nearest grid intersection");
    uv_action(modify, "Match UVs", cmd("texMatchUVs", QJsonObject{{"tolerance", 0.01}}), {}, true,
              "Move the selected UVs to their nearest neighbors");
    uv_action(modify, "Normalize", cmd("polyNormalizeUV", QJsonObject{{"normalizeType", 1}}), {}, true,
              "Scale the selected UVs to fit the 0-1 space");
    uv_action(modify, "Rotate", cmd("polyEditUV", QJsonObject{{"angle", 90.0}}), {}, true, "Rotate the selected UVs");
    uv_action(modify, "Symmetrize", [this] { symmetrize(); }, {}, true, "Mirror the selected UVs across an axis");
    uv_action(modify, "Unitize", cmd("polyForceUV", QJsonObject{{"unitize", true}}), {}, true,
              "Unitize the selected UVs within the 0-1 space");
    modify->addSeparator();
    uv_action(modify, "Distribute Shells", cmd("texDistributeShells", QJsonObject{{"direction", "u"}, {"spacing", 0.0}}), {}, true,
              "Distribute the selected UV shells evenly");
    uv_action(modify, "Gather Shells", cmd("texGatherShells"), {}, false, "Gather the selected UV shells together");
    uv_action(modify, "Layout", cmd("u3dLayout"), "Ctrl+L", true, "Pack the selected UV shells");
    uv_action(modify, "Layout Along", cmd("texLayoutAlong", QJsonObject{{"direction", "u"}}), {}, true,
              "Pack the selected UV shells along U or V");
    uv_action(modify, "Orient Shells", cmd("texOrientShells"), {}, false, "Orient the selected UV shells");
    uv_action(modify, "Orient Shells to Edges", cmd("texOrientEdge"), {}, false,
              "Orient the selected UV shells using the selected edges");
    uv_action(modify, "Randomize Shells", cmd("texRandomizeShells", QJsonObject{{"translate", 0.1}, {"rotate", 15.0}, {"scale", 10.0}, {"seed", 1}}),
              {}, true, "Randomly move, rotate and scale the selected UV shells");
    uv_action(modify, "Snap and Stack", cmd("texSnapStackShells"), {}, false, "Snap and stack the selected UV shells");
    uv_action(modify, "Snap Together", [this] { snap_together(false); }, {}, true, "Snap two UV shells together");
    uv_action(modify, "Stack Shells", cmd("texStackShells"), {}, false, "Stack the selected UV shells");
    uv_action(modify, "Stack and Orient Shells", [this] {
        run("texOrientShells");
        run("texStackShells");
        Host::get()->poke();
    }, {}, false, "Stack and orient the selected UV shells");
    uv_action(modify, "Stack Similar Shells", cmd("polyUVStackSimilarShells"), {}, true, "Stack similar UV shells");
    uv_action(modify, "Unstack Shells", cmd("texUnstackShells"), {}, true, "Unstack the selected UV shells");
    modify->addSeparator();
    uv_action(modify, "Map Border", [this] {
        run("polyUVRectangle");
        run("polyNormalizeUV", QJsonObject{{"normalizeType", 0}, {"preserveAspectRatio", false}});
        Host::get()->poke();
    }, {}, true, "Map the selected border");
    uv_action(modify, "Optimize", cmd("u3dOptimize"), {}, true, "Optimize the selected UVs");
    uv_action(modify, "Straighten Border", cmd("polyStraightenUVBorder"), {}, true, "Straighten the selected UV border");
    uv_action(modify, "Straighten Shell", cmd("texStraightenShell"), {}, false, "Straighten the selected UV shell");
    uv_action(modify, "Straighten UVs", cmd("texStraightenUVs", QJsonObject{{"angle", 30.0}}), {}, true,
              "Straighten the selected UVs");
    uv_action(modify, "Unfold", cmd("u3dUnfold"), "Ctrl+U", true, "Unfold the selected UVs");
    modify->addSeparator();
    uv_action(modify, "Warp Image", [this, meshes] {
        const QJsonArray m = meshes();
        if (m.isEmpty()) {
            log("// Warning: Warp Image: select a mesh //", 4);
            return;
        }
        const QString mesh = m.first().toString();
        QStringList sets;
        for (const QJsonValue& v : ask("polyUVSet", QJsonObject{{"args", QJsonArray{mesh}}, {"query", true}, {"allUVSets", true}}).toArray()) sets << v.toString();
        QDialog d(this);
        d.setWindowTitle("Warp Image Options");
        auto* f = new QFormLayout(&d);
        auto* in = new QLineEdit(&d);
        auto* browse = new QPushButton("Browse...", &d);
        auto* row = new QHBoxLayout();
        row->addWidget(in, 1);
        row->addWidget(browse);
        connect(browse, &QPushButton::clicked, &d, [&d, in] {
            const QString p = QFileDialog::getOpenFileName(&d, "Image", QString(), "Images (*.png *.jpg *.jpeg *.tif *.tiff *.tga *.exr *.bmp)");
            if (!p.isEmpty()) in->setText(p);
        });
        f->addRow("Input image:", row);
        auto* iuv = new QComboBox(&d);
        auto* ouv = new QComboBox(&d);
        iuv->addItems(sets);
        ouv->addItems(sets);
        if (sets.size() > 1) ouv->setCurrentIndex(1);
        f->addRow("Input UV set:", iuv);
        f->addRow("Output UV set:", ouv);
        auto* xr = new QSpinBox(&d);
        auto* yr = new QSpinBox(&d);
        for (QSpinBox* b : {xr, yr}) {
            b->setRange(1, 16384);
            b->setValue(1024);
        }
        f->addRow("X resolution:", xr);
        f->addRow("Y resolution:", yr);
        auto* aa = new QCheckBox("Anti-alias", &d);
        f->addRow(aa);
        auto* out = new QLineEdit(&d);
        f->addRow("Output file:", out);
        auto* buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &d);
        connect(buttons, &QDialogButtonBox::accepted, &d, &QDialog::accept);
        connect(buttons, &QDialogButtonBox::rejected, &d, &QDialog::reject);
        f->addRow(buttons);
        if (d.exec() != QDialog::Accepted || in->text().isEmpty()) return;
        QString o = out->text();
        if (o.isEmpty()) o = QFileInfo(in->text()).absolutePath() + "/" + QFileInfo(in->text()).completeBaseName() + "_warped.png";
        exec("polyWarpImage", QJsonObject{{"args", QJsonArray{mesh}}, {"inputName", in->text()}, {"outputName", o}, {"inputUvSetName", iuv->currentText()},
                                          {"outputUvSetName", ouv->currentText()}, {"xResolution", xr->value()}, {"yResolution", yr->value()}, {"antiAlias", aa->isChecked()}});
    }, {}, true, "Warp an image using the mesh's UVs");

    // ---------------- Tools ----------------
    UvMenu* tools = menu("Tools");
    QAction* hide = uv_action(tools, "Hide UV Toolkit", {}, {}, false, "Toggle the UV Toolkit panel");
    connect(hide, &QAction::triggered, this, [this, hide] {
        if (!toolkit_) return;
        toolkit_->setVisible(!toolkit_->isVisible());
        hide->setText(toolkit_->isVisible() ? "Hide UV Toolkit" : "Show UV Toolkit");
    });
    connect(tools, &QMenu::aboutToShow, hide, [this, hide] {
        hide->setText(toolkit_ && toolkit_->isVisible() ? "Hide UV Toolkit" : "Show UV Toolkit");
    });
    tools->addSeparator();
    for (auto [label, shortcut, tool] : {std::tuple{"Select", "Q", "select"}, std::tuple{"Move", "W", "move"},
                                         std::tuple{"Rotate", "E", "rotate"}, std::tuple{"Scale", "R", "scale"}}) {
        const QString t = tool;
        uv_action(tools, label, [this, t] { canvas_->set_tool(t); }, shortcut, true);
    }
    tools->addSeparator();
    for (auto [label, tool] : {std::pair{"Lattice", "lattice"}, std::pair{"Move UV Shell", "shell"},
                               std::pair{"Smooth", "smooth"}, std::pair{"Smudge", "brush:smear"},
                               std::pair{"Tweak", "tweak"}}) {
        const QString t = tool;
        uv_action(tools, label, [this, t] { canvas_->set_tool(t); }, {}, true);
    }
    uv_section(tools, "Brushes");
    for (auto [label, tool] : {std::pair{"Optimize", "brush:optimize"}, std::pair{"Unfold", "brush:unfold"}}) {
        const QString t = tool;
        uv_action(tools, label, [this, t] { canvas_->set_tool(t); }, {}, true);
    }
    tools->addSeparator();
    for (auto [label, tool] : {std::pair{"Cut", "cut"}, std::pair{"Grab", "brush:grab"},
                               std::pair{"Pinch", "brush:pinch"}, std::pair{"Sew", "sew"}, std::pair{"Smear", "brush:smear"}}) {
        const QString t = tool;
        uv_action(tools, label, [this, t] { canvas_->set_tool(t); }, {}, true);
    }
    for (auto [label, tip] : {std::pair{"Pin", "Lock the selected UVs so they do not move"},
                              std::pair{"Pin Tool", "Interactively lock UVs to prevent further modification"}}) {
        QAction* a = uv_action(tools, label, [this] { canvas_->set_tool("brush:pin"); Host::get()->poke(); }, {}, true, tip,
                               [this] { show_pin_tool_settings(); });
        a->setCheckable(true);
        a->setProperty("uvPinRole", "pinTool");
        a->setObjectName(QString("uvPinTools_%1").arg(label));
    }
    uv_action(tools, "Symmetrize", [this] { symmetrize(); }, {}, true);

    // ---------------- View ----------------
    UvMenu* view = menu("View");
    uv_section(view, "Display Mode");
    auto* modes = new QActionGroup(this);
    modes->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
    wireframe_act_ = uv_radio(view, modes, "Wireframe", !canvas_->shaded, [this](bool on) {
        if (on) { canvas_->shaded = false; sync_ui(); canvas_->update(); }
    }, "4", true);
    shaded_act_ = uv_radio(view, modes, "Shaded", canvas_->shaded, [this](bool on) {
        if (on) { canvas_->shaded = true; sync_ui(); canvas_->update(); }
    }, "5", true);
    view->addSeparator();
    distortion_act_ = uv_check(view, "UV Distortion", canvas_->show_distortion, [this](bool on) {
        canvas_->show_distortion = on; sync_ui(); canvas_->update();
    }, "7", true, "Identify stretched (red) and compressed (blue) UV areas");
    view->addSeparator();
    shell_borders_act_ = uv_action(view, "Toggle Shell Borders", [this] {
        canvas_->show_shell_borders = !canvas_->show_shell_borders;
        sync_ui();
        canvas_->update();
    }, "8", false, "Toggle the coloring of UV shell borders");
    texture_borders_act_ = uv_check(view, "Texture Borders", canvas_->show_texture_borders, [this](bool on) {
        canvas_->show_texture_borders = on; sync_ui(); canvas_->update();
    }, "9", true, "Emphasize texture border edges");
    view->addSeparator();
    grid_act_ = uv_check(view, "Grid", canvas_->show_grid, [this](bool on) {
        canvas_->show_grid = on; sync_ui(); canvas_->update();
    }, {}, true, "Turn the grid on or off");
    toolbar_act_ = uv_check(view, "Toolbar", true, [this](bool on) {
        if (auto* tb = findChild<QToolBar*>("uvTopToolbar")) tb->setVisible(on);
    }, {}, false, "Show or hide the toolbar");
    uv_unavailable(view, "Custom Shelf", false, 1);
    UvMenu* hud = uv_sub_menu(view, "Heads-Up Display");
    uv_unavailable(hud, "Isolate Select", false, 1);
    uv_check(hud, "UV Position", true, [this](bool on) { canvas_->show_uv_position = on; canvas_->update(); });
    uv_check(hud, "UV Statistics", true, [this](bool on) { canvas_->show_uv_stats = on; canvas_->update(); }, {}, true,
             "Display UV statistics in the editor view");
    view->addSeparator();
    UvMenu* isolate = uv_sub_menu(view, "Isolate Select");
    uv_unavailable(isolate, "View Selected", false, 0, "Ctrl+1");
    uv_unavailable(isolate, "Load Set");
    uv_unavailable(isolate, "Add Selected");
    uv_unavailable(isolate, "Remove Selected");
    uv_unavailable(isolate, "Remove All");
    view->addSeparator();
    uv_action(view, "Frame All", [this] { canvas_->frame(false); }, "A", false, "Frame all UVs in the view");
    uv_action(view, "Frame Selection", [this] { canvas_->frame(true); }, "F", false, "Frame the selected UVs in the view");
    view->addSeparator();
    uv_action(view, "Undo View Change", [this] { canvas_->undo_view(false); }, "Alt+Z", false, "Undo the last view change");
    uv_action(view, "Redo View Change", [this] { canvas_->undo_view(true); }, "Alt+Y", false, "Redo the last undone view change");

    // ---------------- Image ----------------
    UvMenu* image = menu("Image");
    display_image_act_ = uv_check(image, "Display", canvas_->show_image, [this](bool on) {
        canvas_->show_image = on; sync_ui(); canvas_->update();
    }, "6", false, "Show or hide the texture image");
    image->addSeparator();
    dim_act_ = uv_check(image, "Dim", canvas_->dim_image, [this](bool on) {
        canvas_->dim_image = on; sync_ui(); canvas_->update();
    }, {}, true, "Reduce the brightness of the displayed texture image");
    unfiltered_act_ = uv_check(image, "Unfiltered", canvas_->image_unfiltered, [this](bool on) {
        canvas_->image_unfiltered = on; sync_ui(); canvas_->update();
    }, {}, false, "Turn off pixel blurring to show exact pixel boundaries");
    uv_section(image, "Channels");
    auto* channels = new QActionGroup(this);
    channels->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
    int ch = 0;
    for (const char* label : {"RGB", "RGBA", "Alpha"}) {
        const int k = ch++;
        QAction* a = uv_radio(image, channels, label, k == canvas_->image_channels, [this, k](bool on) {
            if (!on) return;
            canvas_->image_channels = k;
            sync_ui();
            canvas_->update();
        });
        channel_actions_.append(a);
    }
    image->addSeparator();
    uv_action(image, "Image Range", [this] {
        QDialog d(this);
        d.setWindowTitle("Image Range");
        auto* f = new QFormLayout(&d);
        auto* lo = number(canvas_->image_lo, 0.0, 1.0, &d);
        auto* hi = number(canvas_->image_hi, 0.0, 1.0, &d);
        f->addRow("Minimum:", lo);
        f->addRow("Maximum:", hi);
        auto* b = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel | QDialogButtonBox::Reset, &d);
        connect(b, &QDialogButtonBox::accepted, &d, &QDialog::accept);
        connect(b, &QDialogButtonBox::rejected, &d, &QDialog::reject);
        connect(b->button(QDialogButtonBox::Reset), &QPushButton::clicked, &d, [lo, hi] {
            lo->setValue(0.0);
            hi->setValue(1.0);
        });
        f->addRow(b);
        if (d.exec() != QDialog::Accepted) return;
        canvas_->image_lo = lo->value();
        canvas_->image_hi = std::max(hi->value(), lo->value() + 1e-3);
        canvas_->update();
    }, {}, true, "Set how much of the texture image appears in the UV view");
    image->addSeparator();
    image_ratio_act_ = uv_check(image, "Image Ratio", canvas_->image_ratio, [this](bool on) {
        canvas_->image_ratio = on; sync_ui(); canvas_->update();
    }, {}, false, "Show texture space with the image's width-to-height ratio");
    pixel_snap_act_ = uv_check(image, "Pixel Snap", canvas_->pixel_snap, [this](bool on) {
        canvas_->pixel_snap = on; sync_ui(); canvas_->update();
    }, {}, true, "Automatically snap UVs to pixel corners or centers");
    bake_act_ = uv_check(image, "UV Editor Baking", ask("uiPref", QJsonObject{{"args", QJsonArray{"uvEditorBaking"}}}).toBool(), [this](bool on) {
        exec_quiet("uiPref", QJsonObject{{"args", QJsonArray{"uvEditorBaking", on}}});
        sync_ui();
        Host::get()->poke();
    }, {}, true, "Bake the texture image and store it in memory");
    connect(image, &QMenu::aboutToShow, this, [this] {
        if (!bake_act_) return;
        QSignalBlocker hold(bake_act_);
        bake_act_->setChecked(ask("uiPref", QJsonObject{{"args", QJsonArray{"uvEditorBaking"}}}).toBool());
    });
    image->addSeparator();
    uv_action(image, "Measure Pixel Distance", [this] {
        QString err;
        const QString out = uv_measure_result(canvas_, 2, &err);
        if (!err.isEmpty()) {
            log(QString("// Warning: Measure Pixel Distance: %1 //").arg(err), 4);
            return;
        }
        const QSize sz = canvas_->image_size();
        if (!sz.isEmpty())
            log(QString("// Result: %1 pixels (%2 x %3 image) //").arg(out).arg(sz.width()).arg(sz.height()), 0);
        else
            log(QString("// Result: %1 //").arg(out), 0);
    }, {}, false, "Measure the pixel distance between two selected UVs");
    image->addSeparator();
    uv_action(image, "Create PSD Network...", [this] { create_psd_network(this); }, {}, false, "Create a PSD file texture node");
    uv_action(image, "Update PSD Networks", [] {
        const QJsonValue r = exec("updatePsdNetworks");
        const QJsonArray files = r.toArray();
        log(files.isEmpty() ? QString("// Warning: Update PSD Networks: there are no PSD networks //") : QString("// Result: %1 updated //").arg(files.size()), files.isEmpty() ? 4 : 1);
        Host::get()->poke();
    }, {}, false, "Refresh all PSD textures in the current scene");
    uv_action(image, "UV Snapshot...", [this, meshes] {
        const QJsonArray m = meshes();
        if (m.isEmpty()) return;
        const QString f = QFileDialog::getSaveFileName(this, "UV Snapshot", "uv_snapshot.png", "PNG (*.png)");
        if (f.isEmpty()) return;
        exec("select", QJsonObject{{"args", m}});
        exec("uvSnapshot", QJsonObject{{"name", f}, {"xResolution", 2048}, {"yResolution", 2048}});
    }, {}, false, "Draw the UVs into an image file");

    // ---------------- Textures ----------------
    UvMenu* textures = menu("Textures");
    connect(textures, &QMenu::aboutToShow, this, [this, textures, meshes] {
        textures->clear();
        QAction* chk = textures->addAction("Checker Map");
        chk->setCheckable(true);
        chk->setChecked(canvas_->show_checker);
        chk->setProperty("optionBox", true);
        chk->setToolTip("Apply a checker texture to the UV mesh");
        connect(chk, &QAction::toggled, this, [this](bool on) {
            canvas_->show_checker = on;
            canvas_->update();
            exec_quiet("uiPref", QJsonObject{{"args", QJsonArray{"uvChecker", on}}});
            sync_ui();
            Host::get()->poke();
        });
        textures->addSeparator();
        const QJsonArray m = meshes();
        QStringList shaders;
        for (const QJsonValue& mesh : m) {
            const QJsonArray sgs = ask("listConnections", QJsonObject{{"args", QJsonArray{mesh}}, {"type", "shadingEngine"}}).toArray();
            for (const QJsonValue& sg : sgs) {
                const QJsonArray mats = ask("listConnections", QJsonObject{{"args", QJsonArray{sg.toString() + ".surfaceShader"}}}).toArray();
                for (const QJsonValue& mat : mats)
                    if (!shaders.contains(mat.toString())) shaders << mat.toString();
            }
        }
        if (shaders.isEmpty()) {
            QAction* none = textures->addAction("No texture found");
            none->setEnabled(false);
            return;
        }
        auto* group = new QActionGroup(textures);
        group->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
        for (int i = 0; i < shaders.size(); ++i) {
            QAction* a = textures->addAction(shaders.at(i));
            a->setCheckable(true);
            a->setChecked(i == 0);
            group->addAction(a);
            a->setEnabled(false);
            a->setToolTip("Not implemented yet");
            a->setStatusTip("Not implemented yet");
        }
    });

    // ---------------- UV Sets ----------------
    UvMenu* sets = menu("UV Sets");
    connect(sets, &QMenu::aboutToShow, this, [this, sets, meshes] {
        sets->clear();
        uv_action(sets, "UV Set Editor", [] { mel_action("UVSetEditor;"); });
        sets->addSeparator();
        const QJsonArray m = meshes();
        QStringList meshList;
        for (const QJsonValue& v : m) meshList << v.toString();
        auto mesh_sets = [](const QString& mesh) {
            QStringList out;
            if (!mesh.isEmpty())
                for (const QJsonValue& v : ask("polyUVSet", QJsonObject{{"args", QJsonArray{mesh}}, {"query", true}, {"allUVSets", true}}).toArray()) out << v.toString();
            return out;
        };
        auto mesh_current = [](const QString& mesh) {
            if (mesh.isEmpty()) return QString();
            const QJsonArray c = ask("polyUVSet", QJsonObject{{"args", QJsonArray{mesh}}, {"query", true}, {"currentUVSet", true}}).toArray();
            return c.isEmpty() ? QString() : c.first().toString();
        };
        QStringList names;
        QString cur;
        bool first = true;
        for (const QString& mesh : meshList) {
            const QStringList mine = mesh_sets(mesh);
            if (first) {
                names = mine;
                cur = mesh_current(mesh);
                first = false;
            } else {
                for (int i = names.size() - 1; i >= 0; --i)
                    if (!mine.contains(names.at(i))) names.removeAt(i);
                if (mesh_current(mesh) != cur) cur.clear();
            }
        }
        UvMenu* copy = uv_sub_menu(sets, "Copy UVs to UV Set");
        if (names.isEmpty()) {
            QAction* none = copy->addAction("No object selected.");
            none->setEnabled(false);
        }
        for (const QString& n : names) {
            QAction* a = copy->addAction(n);
            const bool canCopy = n != cur || cur.isEmpty();
            a->setEnabled(canCopy);
            a->setToolTip("Copy the selected face's UVs from the active UVset to the specified UVset");
            connect(a, &QAction::triggered, this, [meshList, n, mesh_current] {
                for (const QString& mesh : meshList) {
                    const QString c = mesh_current(mesh);
                    if (c.isEmpty() || c == n) continue;
                    exec("polyCopyUV", QJsonObject{{"args", QJsonArray{mesh}}, {"uvSetNameInput", c}, {"uvSetName", n}});
                }
                Host::get()->poke();
            });
        }
        uv_action(sets, "Copy into New UV Set", [meshList, mesh_current] {
            for (const QString& mesh : meshList) {
                const QString c = mesh_current(mesh);
                if (c.isEmpty()) continue;
                exec("polyUVSet", QJsonObject{{"args", QJsonArray{mesh}}, {"copy", true}, {"uvSet", c}});
            }
            Host::get()->poke();
        }, {}, true, "Copy the selected face's UVs from the active UVset to a new UVset");
        sets->addSeparator();
        uv_action(sets, "Create Empty UV Set", [meshList] {
            for (const QString& mesh : meshList)
                exec("polyUVSet", QJsonObject{{"args", QJsonArray{mesh}}, {"create", true}});
            Host::get()->poke();
        }, {}, true, "Create a new empty UV set");
        bool canDelete = false;
        for (const QString& mesh : meshList) canDelete = canDelete || mesh_sets(mesh).size() > 1;
        QAction* del = uv_action(sets, "Delete Current UV Set", [meshList, mesh_current, mesh_sets] {
            for (const QString& mesh : meshList) {
                if (mesh_sets(mesh).size() <= 1) continue;
                const QString c = mesh_current(mesh);
                if (c.isEmpty()) continue;
                exec("polyUVSet", QJsonObject{{"args", QJsonArray{mesh}}, {"delete", true}, {"uvSet", c}});
            }
            Host::get()->poke();
        }, {}, false, "Delete the current UV set");
        del->setEnabled(canDelete);
        if (!canDelete) del->setToolTip("The default UV set cannot be deleted");
        uv_action(sets, "Rename Current UV Set...", [this, meshList, mesh_current] {
            QString initial;
            for (const QString& mesh : meshList) { initial = mesh_current(mesh); if (!initial.isEmpty()) break; }
            bool ok = false;
            const QString to = QInputDialog::getText(this, "Rename UV Set", "New name:", QLineEdit::Normal, initial, &ok);
            if (!ok || to.isEmpty() || to == initial) return;
            for (const QString& mesh : meshList) {
                const QString c = mesh_current(mesh);
                if (c.isEmpty()) continue;
                exec("polyUVSet", QJsonObject{{"args", QJsonArray{mesh}}, {"rename", true}, {"uvSet", c}, {"newUVSet", to}});
            }
            Host::get()->poke();
        }, {}, false, "Rename the current UV set");
        UvMenu* share = uv_sub_menu(sets, "Per Instance Sharing");
        uv_unavailable(share, "Select Shared Instances");
        uv_unavailable(share, "Share Instances");
        uv_unavailable(share, "Make Selected Instance Current");
        sets->addSeparator();
        const bool autoLoad = ask("optionVar", QJsonObject{{"args", QJsonArray{"textureWindowAutoLoadTextures"}}, {"query", true}}).toInt() != 0;
        uv_check(sets, "Auto-Load Textures", autoLoad, [](bool on) {
            set_auto_load_textures(on);
            Host::get()->poke();
        }, {}, false, "Automatically load linked textures for selected UV sets");
        uv_section(sets, "Current UV Set");
        auto* group = new QActionGroup(sets);
        group->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
        for (const QString& n : names) {
            QAction* a = uv_radio(sets, group, n, n == cur, [meshList, n, mesh_sets](bool on) {
                if (!on) return;
                for (const QString& mesh : meshList) {
                    if (!mesh_sets(mesh).contains(n)) continue;
                    exec("polyUVSet", QJsonObject{{"args", QJsonArray{mesh}}, {"currentUVSet", true}, {"uvSet", n}});
                }
                Host::get()->poke();
            });
            a->setToolTip("Make this the current UV set");
        }
    });

    // ---------------- Help ----------------
    UvMenu* help = menu("Help");
    uv_unavailable(help, "Search", false, 0, "Ctrl+F");
    uv_unavailable(help, "Find Menu");
    uv_action(help, "UV Editor Help", [] { QDesktopServices::openUrl(QUrl("https://srlegrand.github.io/Aztek/")); }, "F1", false, "Open the Aztek documentation");
    UvMenu* whatsNew = uv_sub_menu(help, "What's New");
    uv_action(whatsNew, "List of What's New", [] { QDesktopServices::openUrl(QUrl("https://github.com/srlegrand/Aztek/releases")); });
    uv_unavailable(whatsNew, "Highlight What's New", false, 1);
    help->addSeparator();
    uv_action(help, "Help on UV Editor", [] { QDesktopServices::openUrl(QUrl("https://github.com/srlegrand/Aztek#readme")); });
    help->addSeparator();
    uv_action(help, "MEL Command Reference", [] { QDesktopServices::openUrl(QUrl("https://github.com/srlegrand/Aztek/blob/main/docs/COMMANDS.md")); });
    uv_action(help, "Python Command Reference", [] { QDesktopServices::openUrl(QUrl("https://github.com/srlegrand/Aztek/blob/main/docs/COMMANDS.md")); });
    uv_unavailable(help, "Node and Attribute Reference");
    help->addSeparator();
    uv_action(help, "Aztek Home Page", [] { QDesktopServices::openUrl(QUrl("https://srlegrand.github.io/Aztek/")); });
    return bar;
}

namespace {

QString tk_icon_kind(const QString& label) {
    static const QHash<QString, QString> kinds{
        {"Pin", "tk_pin"}, {"Pin Tool", "tk_pin_tool"}, {"Invert Pinning", "tk_invert_pin"},
        {"Unpin", "tk_unpin"}, {"Unpin All", "tk_unpin_all"},
        {"Back-Facing", "tk_sel_back"}, {"Front-Facing", "tk_sel_front"},
        {"Overlapping", "tk_sel_overlap"}, {"Non-Overlapping", "tk_sel_nonoverlap"},
        {"Texture Borders", "tk_sel_border"}, {"Unmapped", "tk_sel_unmapped"}, {"Unmapped Faces", "tk_sel_unmapped"},
        {"Automatic", "tk_create_auto"}, {"Normal-Based", "tk_create_normal"}, {"Cylindrical", "tk_create_cyl"},
        {"Planar", "tk_create_planar"}, {"Spherical", "tk_create_sphere"}, {"Best Plane", "tk_create_best"},
        {"Camera-Based", "tk_create_cam"}, {"Contour Stretch", "tk_create_contour"},
        {"Auto-Seams", "tk_cut_autoseam"}, {"Cut", "tk_cut_cut"}, {"Cut Tool", "tk_cut_tool"},
        {"Create UV Shell", "tk_cut_create"}, {"Create Shell (Grid)", "tk_cut_grid"},
        {"Sew", "tk_cut_sew"}, {"Sew Tool", "tk_cut_sew_tool"}, {"Stitch Together", "tk_cut_stitch"},
        {"Optimize", "tk_opt"}, {"Optimize Tool", "tk_opt_tool"}, {"Unfold", "tk_unfold"}, {"Unfold Tool", "tk_unfold_tool"},
        {"Straighten Border", "tk_straighten_border"}, {"Straighten Shell", "tk_straighten_shell"},
        {"Straighten UVs", "tk_straighten_uv"}, {"Rectangle", "tk_rectangle"},
        {"Linear Align", "tk_linear_align"}, {"Match Grid", "tk_match_grid"}, {"Match UVs", "tk_match_uvs"},
        {"Snap Together", "tk_snap_together"}, {"Snap Together (B to A)", "tk_snap_together"}, {"Snap and Stack", "tk_snap_stack"},
        {"Normalize", "tk_normalize"}, {"Normalize U", "tk_normalize"}, {"Normalize V", "tk_normalize"},
        {"Orient Shells", "tk_orient"}, {"Orient to Edges", "tk_orient_edge"}, {"Orient Shells to Edges", "tk_orient_edge"},
        {"Stack Shells", "tk_stack"}, {"Unstack Shells", "tk_unstack"}, {"Stack and Orient", "tk_stack_orient"},
        {"Stack Similar", "tk_stack_similar"}, {"Gather Shells", "tk_gather"}, {"Randomize Shells", "tk_randomize"},
        {"Measure", "tk_measure"}, {"Layout", "tk_layout"}, {"Layout Along U", "tk_layout_along"}, {"Layout Along V", "tk_layout_along"},
        {"Layout Along", "tk_layout_along"},
        {"Grab", "tk_grab"}, {"Lattice", "tk_lattice"}, {"Pinch", "tk_pinch"}, {"Smear", "tk_smear"}, {"Unfold Along", "tk_unfold_along"},
        {"Symmetrize", "tk_symmetrize"}, {"Distribute", "tk_distribute"}, {"Flip", "tk_flip"},
    };
    return kinds.value(label, "tk_generic");
}

QString tk_tip(const QString& label) {
    static const QHash<QString, QString> tips{
        {"Pin", "Lock selected components to prevent further modification.\nShift + LMB: Options"},
        {"Pin Tool", "Interactively lock UVs to prevent further modification.\nShift + LMB: Tool Settings"},
        {"Invert Pinning", "Invert the pinning of the selected UVs"},
        {"Unpin", "Unpin the selected UVs"}, {"Unpin All", "Unpin all UVs of the selected objects"},
        {"Back-Facing", "Select UV back-facing components"}, {"Front-Facing", "Select UV front-facing components"},
        {"Overlapping", "Select overlapping UV components"}, {"Non-Overlapping", "Select non-overlapping UV components"},
        {"Texture Borders", "Select texture border components"}, {"Unmapped", "Select unmapped faces in current UV set"},
        {"Automatic", "Automatically project UVs onto the selected faces"},
        {"Normal-Based", "Project UVs along the face normals"}, {"Cylindrical", "Cylindrical projection"},
        {"Planar", "Planar projection"}, {"Spherical", "Spherical projection"}, {"Best Plane", "Best plane projection"},
        {"Camera-Based", "Camera-based projection"}, {"Contour Stretch", "Contour stretch projection"},
        {"Auto-Seams", "Automatically select and cut seams for the selected objects or shells"},
        {"Cut", "Cut UVs along the selected edges"}, {"Cut Tool", "Interactively split UVs by dragging along edges"},
        {"Create UV Shell", "Create a UV shell along the selected border"},
        {"Create Shell (Grid)", "Create a UV shell laid out as a grid"}, {"Sew", "Sew UVs along the selected edges"},
        {"Sew Tool", "Interactively weld UVs together by dragging along edges"},
        {"Stitch Together", "Stitch neighboring UV shells together"},
        {"Optimize", "Automatically move UVs for better texture space distribution"},
        {"Optimize Tool", "Interactively untangle and relax the spacing between UVs"},
        {"Unfold", "Unfold the selected UVs"}, {"Unfold Tool", "Interactively unwrap a UV mesh and reduce overlaps"},
        {"Straighten Border", "Straighten a UV border"}, {"Straighten Shell", "Straighten a UV shell"},
        {"Straighten UVs", "Straighten selected UV edge loops"}, {"Linear Align", "Align UVs or UV shells along a linear path"},
        {"Match Grid", "Move selected components to the nearest grid intersection"},
        {"Match UVs", "Move selected UVs to their nearest neighbors"},
        {"Snap Together", "Snap two UV shells together using a selected UV point on each shell"},
        {"Snap and Stack", "Snap and stack multiple shells using selected components on each shell"},
        {"Normalize", "Scale selected components to fit within the 0-1 texture space"},
        {"Orient Shells", "Orient selected UV shells"}, {"Orient to Edges", "Orient selected UV shells using selected edges"},
        {"Stack Shells", "Stack selected UV shells on top of each other"},
        {"Unstack Shells", "Unstack selected UV shells"}, {"Stack and Orient", "Stack and orient selected UV shells"},
        {"Stack Similar", "Stack similar UV shells"}, {"Gather Shells", "Gather selected UV shells together"},
        {"Randomize Shells", "Randomize selected UV shells"}, {"Measure", "Measure between two selected components"},
        {"Layout", "Pack UV shells"}, {"Layout Along", "Pack UV shells along the U or V axis"},
        {"Grab", "Interactively move UVs under the tool cursor"},
        {"Lattice", "Modify the layout of multiple components using a lattice deformer"},
        {"Pinch", "Interactively pull UVs in towards the center of the tool cursor"},
        {"Smear", "Interactively pull UVs tangent to their original surface position"},
        {"Symmetrize", "Interactively mirror UVs across an axis using topological symmetry"},
        {"Distribute", "Distribute selected UVs evenly along either the U or V axis"},
        {"Flip", "Flip components horizontally or vertically according to the selection's pivot location"},
    };
    return tips.value(label);
}

} // namespace

QWidget* UvEditor::build_toolkit() {
    auto* panel = new QWidget(this);
    panel->setObjectName("uvToolkit");
    panel->setMinimumWidth(270);
    panel->setStyleSheet(
        "QWidget#uvToolkit { background: #3a3a3a; }"
        "QLabel { color: #d0d0d0; }"
        "QRadioButton, QCheckBox { color: #d0d0d0; spacing: 5px; }"
        "QToolButton#uvTkSection { background: #3c3c3c; color: #d0d0d0; border: none; border-radius: 2px;"
        "  text-align: left; padding: 4px 6px; font-weight: bold; }"
        "QToolButton#uvTkSection:hover { background: #454545; }"
        "QToolButton#uvTkSection:checked { background: #3c3c3c; }"
        "QToolButton#uvTkModeButton { background: #3f3f3f; border: none; padding: 2px; }"
        "QToolButton#uvTkModeButton:hover { background: #4a4a4a; }"
        "QToolButton#uvTkModeButton:checked { background: #5285a6; }"
        "QPushButton { background: #4a4a4a; color: #d6d6d6; border: 1px solid #555; padding: 3px 6px; }"
        "QPushButton:hover { background: #555; }"
        "QToolButton#uvTkToolButton { background: #4a4a4a; color: #d6d6d6; border: none; border-radius: 2px; text-align: left; padding: 1px 3px; }"
        "QToolButton#uvTkToolButton:hover { background: #565656; }"
        "QToolButton#uvTkToggle { background: #4a4a4a; color: #d6d6d6; border: none; border-radius: 2px; }"
        "QToolButton#uvTkToggle:hover { background: #565656; }"
        "QToolButton#uvTkToggle:checked { background: #5285a6; color: #f0f0f0; }"
        "QToolButton#uvTkToggle:disabled { color: #777; background: #3f3f3f; }"
        "QWidget#uvTkSub { background: #494949; }"
        "QComboBox, QLineEdit, QDoubleSpinBox, QSpinBox { background: #4a4a4a; color: #d6d6d6; border: 1px solid #555; padding: 2px 4px; }"
        "QScrollArea { background: #3a3a3a; border: none; }"
        "QWidget#uvTkPage { background: #3a3a3a; }");
    auto* outer = new QVBoxLayout(panel);
    outer->setContentsMargins(0, 0, 0, 0);
    outer->setSpacing(0);
    auto* title = new QLabel("UV Toolkit", panel);
    title->setStyleSheet("QLabel { background: #3a3a3a; color: #d0d0d0; padding: 5px 10px; border-bottom: 1px solid #2b2b2b; }");
    outer->addWidget(title);
    auto* tkMenu = new QMenuBar(panel);
    tkMenu->setNativeMenuBar(false);
    tkMenu->setStyleSheet("QMenuBar { background: #3a3a3a; color: #d0d0d0; border: none; } QMenuBar::item { background: transparent; padding: 2px 8px; } QMenuBar::item:selected { background: #5285a6; }");
    QMenu* optMenu = tkMenu->addMenu("Options");
    optMenu->addAction("Reset All UV Toolkit Panel Settings", [this] {
        reset_ui();
        canvas_->reset_pivot();
    });
    optMenu->addAction("Reset Layout", [this] {
        for (QToolButton* b : findChildren<QToolButton*>()) {
            if (!b->property("uvFold").toBool()) continue;
            const bool open = b->text() == "Selection";
            if (b->isChecked() != open) b->setChecked(open);
            b->setArrowType(open ? Qt::DownArrow : Qt::RightArrow);
        }
        if (auto* scroll = findChild<QScrollArea*>("uvToolkitScroll"))
            if (auto* bar = scroll->verticalScrollBar()) bar->setValue(0);
    });
    QMenu* helpMenu = tkMenu->addMenu("Help");
    helpMenu->addAction("Help on UV Toolkit", [] { QDesktopServices::openUrl(QUrl("https://github.com/srlegrand/Aztek#readme")); });
    outer->addWidget(tkMenu);

    auto* scroll = new QScrollArea(panel);
    scroll->setObjectName("uvToolkitScroll");
    scroll->setWidgetResizable(true);
    scroll->setHorizontalScrollBarPolicy(Qt::ScrollBarAlwaysOff);
    scroll->setMinimumWidth(270);
    auto* w = new QWidget(scroll);
    w->setObjectName("uvTkPage");
    auto* page = new QVBoxLayout(w);
    page->setContentsMargins(4, 2, 4, 4);
    page->setSpacing(3);

    // Two-to-a-row icon-and-text buttons, each running a command on what is selected here.
    auto buttons = [this](QWidget* body, QList<std::pair<QString, std::function<void()>>> items,
                          QHash<QString, std::function<void()>> options = {}) {
        auto* g = new QGridLayout(body);
        g->setContentsMargins(0, 2, 0, 4);
        g->setSpacing(2);
        int i = 0;
        for (auto& [label, fn] : items) {
            auto* b = new UvShiftToolButton(body);
            b->setObjectName("uvTkToolButton");
            b->setText(label);
            b->setIcon(uv_icon(tk_icon_kind(label), 16));
            b->setIconSize(QSize(16, 16));
            b->setToolButtonStyle(Qt::ToolButtonTextBesideIcon);
            b->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
            b->setFixedHeight(22);
            QString tip = tk_tip(label);
            if (options.contains(label)) {
                b->shift_fn = options.value(label);
                tip += "\nShift + LMB: Options";
            }
            b->setToolTip(tip);
            connect(b, &QToolButton::clicked, this, fn);
            g->addWidget(b, i / 2, i % 2);
            ++i;
        }
        return g;
    };
    auto mappingOptions = [this](const QString& kind) {
        QPointer<UvEditor> self(this);
        auto runner = [self](const QString& c, const QJsonObject& call) {
            if (!self) return;
            self->run(c, call);
            Host::get()->poke();
        };
        return [this, kind, runner] { open_uv_mapping_options(this, kind, QPoint(), runner); };
    };
    auto cmd = [this](const QString& c, const QJsonObject& call = QJsonObject()) {
        return [this, c, call] {
            run(c, call);
            Host::get()->poke();
        };
    };
    auto select_faces = [this](const QString& c, const QJsonObject& flags) {
        return [this, c, flags] {
            QJsonObject call = flags;
            QJsonArray meshes;
            for (const QString& m : canvas_->mesh_paths()) meshes.append(m);
            if (meshes.isEmpty()) return;
            call["args"] = meshes;
            const QJsonValue faces = ask(c, call);
            if (faces.toArray().isEmpty()) exec("select", QJsonObject{{"args", meshes}});
            else exec("select", QJsonObject{{"args", faces}});
            canvas_->set_mode("face");
            Host::get()->poke();
        };
    };
    auto divider = [](QWidget* parent, int height) {
        auto* d = new QFrame(parent);
        d->setFixedWidth(8);
        auto* l = new QVBoxLayout(d);
        l->setContentsMargins(3, 3, 3, 3);
        auto* line = new QFrame(d);
        line->setFixedWidth(1);
        line->setStyleSheet("background: #555; border: none;");
        l->addWidget(line);
        return d;
    };

    auto tool_btn = [this](QWidget* parent, const QString& label, std::function<void()> fn,
                           std::function<void()> shift_fn = {}) {
        auto* b = new UvShiftToolButton(parent);
        b->setObjectName("uvTkToolButton");
        b->setText(label);
        b->setIcon(uv_icon(tk_icon_kind(label), 16));
        b->setIconSize(QSize(16, 16));
        b->setToolButtonStyle(Qt::ToolButtonTextBesideIcon);
        b->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
        b->setFixedHeight(22);
        QString tip = tk_tip(label);
        if (shift_fn) {
            b->shift_fn = std::move(shift_fn);
            tip += "\nShift + LMB: Options";
        }
        b->setToolTip(tip);
        if (fn) connect(b, &QToolButton::clicked, this, fn);
        return b;
    };
    auto subarea = [](QWidget* parent) {
        auto* w = new QWidget(parent);
        w->setObjectName("uvTkSub");
        return w;
    };

    // Selection, as the reference's expanded by default: the five modes, selection count, style, symmetry and
    // constraints, All/Clear/Inverse and grow/shrink.
    {
        QWidget* body = fold(page, "Selection", w);
        auto* v = new QVBoxLayout(body);
        v->setContentsMargins(4, 4, 4, 4);
        v->setSpacing(3);
        auto* types = new QHBoxLayout();
        types->setSpacing(2);
        auto* typeGroup = new QActionGroup(body);
        typeGroup->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
        const QStringList modeLabels{"Vertex", "Edge", "Face", "UV", "UV Shell"};
        const QStringList modeKeys{"vertex", "edge", "face", "uv", "shell"};
        const QStringList modeIcons{"tk_vertex", "tk_edge", "tk_face", "tk_uv", "tk_uv_shell"};
        const QStringList modeTips{
            "Vertex Selection (F9)\nCtrl + LMB: Convert selection to vertices\nCtrl + Shift + LMB: Convert selection to vertex perimeter\nRMB: Clear selection",
            "Edge Selection (F10)\nCtrl + LMB: Convert selection to edges\nCtrl + Shift + LMB: Convert selection to edge perimeter\nRMB: Clear selection",
            "Face Selection (F11)\nCtrl + LMB: Convert selection to faces\nCtrl + Shift + LMB: Convert selection to face perimeter\nRMB: Clear selection",
            "UV Selection (F12)\nCtrl + LMB: Convert selection to UVs\nCtrl + Shift + LMB: Convert selection to UV perimeter\nRMB: Clear selection",
            "UV Shell Selection (Alt + F12)\nCtrl + LMB: Convert selection to UV Shells\nRMB: Clear selection"};
        for (int i = 0; i < modeKeys.size(); ++i) {
            if (i == 3) types->addWidget(divider(body, 36));
            auto* a = new QAction(modeLabels.at(i), body);
            a->setIcon(uv_icon(modeIcons.at(i), 30));
            a->setCheckable(true);
            a->setToolTip(modeTips.at(i));
            typeGroup->addAction(a);
            const QString m = modeKeys.at(i);
            connect(a, &QAction::triggered, this, [this, m] { canvas_->set_mode(m); Host::get()->poke(); });
            mode_buttons_[m] = a;
            auto* b = new QToolButton(body);
            b->setObjectName("uvTkModeButton");
            b->setDefaultAction(a);
            b->setToolButtonStyle(Qt::ToolButtonIconOnly);
            b->setIconSize(QSize(30, 30));
            b->setFixedSize(36, 36);
            b->setAutoRaise(true);
            types->addWidget(b);
        }
        types->addStretch(1);
        v->addLayout(types);
        auto* count = new QLabel("1 object selected", body);
        count->setObjectName("uvTkSelectionCount");
        count->setAlignment(Qt::AlignCenter);
        v->addWidget(count);
        auto* how = new QButtonGroup(body);
        int i = 0;
        for (auto [label, tool] : {std::pair{"Pick/Marquee", "move"}, {"Drag", "lasso"}, {"Tweak/Marquee", "tweak"}}) {
            auto* r = new QRadioButton(label, body);
            r->setChecked(i++ == 0);
            r->setToolTip(label == "Pick/Marquee" ? "Click to select. Drag to marquee-select."
                         : label == "Drag" ? "Drag components to paint a selection (Tab)"
                                           : "Drag highlighted components to tweak their position, rotation or scale, while using Move, Rotate or Scale tools (MMB). Drag to marquee-select.");
            how->addButton(r);
            const QString t = tool;
            connect(r, &QRadioButton::clicked, this, [this, t] { canvas_->set_tool(t); });
            v->addWidget(r);
        }
        // Symmetry, Selection Constraint and Transform Constraint rows.
        auto row_combo = [&](const QString& label, const QStringList& items, const QString& tip) {
            auto* row = new QHBoxLayout();
            auto* l = new QLabel(label, body);
            l->setToolTip(tip);
            auto* combo = new QComboBox(body);
            no_stray_wheel(combo);
            combo->addItems(items);
            combo->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
            combo->setToolTip(tip);
            row->addWidget(l);
            row->addWidget(combo, 1);
            v->addLayout(row);
            return combo;
        };
        QComboBox* sym = row_combo("Symmetry:", {"Off", "Object X", "Object Y", "Object Z", "World X", "World Y", "World Z", "Topology"}, "Enable Symmetry");
        {
            const auto symq = [](const char* flag) { return ask("symmetricModelling", QJsonObject{{"query", true}, {"queried", QJsonArray{flag}}}); };
            int at = 0;
            if (symq("symmetry").toBool()) {
                const QString about = symq("about").toString();
                const QString axis = symq("axis").toString();
                const int k = axis == "z" ? 2 : axis == "y" ? 1 : 0;
                at = about == "topo" ? 7 : about == "world" ? 4 + k : 1 + k;
            }
            sym->setCurrentIndex(at);
            connect(sym, &QComboBox::activated, this, [](int idx) {
                static const char* axis[] = {"", "x", "y", "z", "x", "y", "z"};
                if (idx == 7) exec("symmetricModelling", QJsonObject{{"edit", true}, {"topoSymmetry", true}});
                else if (idx == 0) exec("symmetricModelling", QJsonObject{{"edit", true}, {"symmetry", false}});
                else exec("symmetricModelling", QJsonObject{{"edit", true}, {"symmetry", true}, {"about", idx >= 4 ? "world" : "object"}, {"axis", axis[idx]}});
                Host::get()->poke();
            });
            auto* symBtn = new QToolButton(body);
            symBtn->setObjectName("uvTkSymmetrize");
            symBtn->setIcon(uv_icon("tk_symmetrize", 22));
            symBtn->setFixedSize(24, 22);
            symBtn->setAutoRaise(true);
            symBtn->setToolTip("Symmetrize: Mirror UVs across an axis using topological symmetry.\nShift + LMB: Options.");
            connect(symBtn, &QToolButton::clicked, this, [this] { symmetrize(); });
            if (auto* row = qobject_cast<QHBoxLayout*>(v->itemAt(v->count() - 1)->layout())) row->addWidget(symBtn);
        }
        QComboBox* selCon = row_combo("Selection Constraint:", {"Off", "Back-Facing", "Front-Facing", "Geometry Borders", "Texture Borders", "UV Edge Loop", "UV Edge Ring", "UV Shell"}, "Conditions for filtering selections");
        connect(selCon, &QComboBox::activated, this, [](int idx) {
            QJsonObject off{{"border", false}, {"uv", false}, {"uvEdgeLoopPropagation", false}, {"uvEdgeRingPropagation", false},
                            {"uvBorderSelection", false}, {"uvFaceOrientation", 0}, {"uvConstraint", true}};
            if (idx == 1) off["uvFaceOrientation"] = 2;
            if (idx == 1 || idx == 2) off["mode"] = 1;
            if (idx == 3) off["border"] = true;
            if (idx == 4) off["uvBorderSelection"] = true;
            if (idx == 5) off["uvEdgeLoopPropagation"] = true;
            if (idx == 6) off["uvEdgeRingPropagation"] = true;
            if (idx == 7) off["uv"] = true;
            exec_quiet("polySelectConstraint", off);
            Host::get()->poke();
        });
        QComboBox* tranCon = row_combo("Transform Constraint:", {"Off", "Edge"}, "Displays the selected transform constraint");
        connect(tranCon, &QComboBox::activated, this, [](int idx) {
            exec_quiet("xformConstraint", QJsonObject{{"type", idx == 1 ? "edge" : "none"}});
            Host::get()->poke();
        });
        auto* selButtons = new QHBoxLayout();
        auto* all = new QPushButton("All", body);
        all->setObjectName("uvTkSelectAll");
        auto* clear = new QPushButton("Clear", body);
        clear->setObjectName("uvTkClearSelection");
        auto* inverse = new QPushButton("Inverse", body);
        inverse->setObjectName("uvTkSelectInverse");
        all->setToolTip("Select all components (Ctrl + Shift + A)");
        clear->setToolTip("Deselect all components");
        inverse->setToolTip("Invert component selection (Ctrl + Shift + I)");
        connect(all, &QPushButton::clicked, this, [this] { canvas_->select_all_uvs(false); });
        connect(clear, &QPushButton::clicked, this, [this] { canvas_->clear_uv_selection(); });
        connect(inverse, &QPushButton::clicked, this, [this] { canvas_->select_all_uvs(true); });
        selButtons->addWidget(all);
        selButtons->addWidget(clear);
        selButtons->addWidget(inverse);
        v->addLayout(selButtons);
        auto* growRow = new QHBoxLayout();
        growRow->setSpacing(4);
        struct GrowBtn { const char* icon; const char* tip; bool grow; bool loop; };
        for (GrowBtn g : {GrowBtn{"shrink_along_loop", "Shrink selection along loop (Ctrl+<)", false, true},
                          GrowBtn{"shrink", "Shrink selection (<)", false, false},
                          GrowBtn{"grow", "Grow selection (>)", true, false},
                          GrowBtn{"grow_along_loop", "Grow selection along Loop (Ctrl+>)", true, true}}) {
            auto* b = new QToolButton(body);
            b->setIcon(uv_icon(g.icon, 20));
            b->setIconSize(QSize(20, 20));
            b->setFixedSize(26, 22);
            b->setAutoRaise(true);
            b->setToolTip(g.tip);
            const bool grow = g.grow, loop = g.loop;
            connect(b, &QToolButton::clicked, this, [grow, loop] {
                exec(grow ? "growSelection" : "shrinkSelection", loop ? QJsonObject{{"alongLoop", true}} : QJsonObject());
                Host::get()->poke();
            });
            growRow->addWidget(b);
        }
        growRow->addStretch(1);
        v->addLayout(growRow);

    // Pinning: pinned UVs stay where they are when unfolded. Shift+LMB opens the option box / tool settings.
    {
        QWidget* body = fold(v, "Pinning", body, true);
        auto* g = new QGridLayout(body);
        g->setContentsMargins(2, 2, 2, 4);
        g->setSpacing(2);
        auto option_btn = [this, body](const QString& label, const QString& role, std::function<void()> fn, std::function<void()> shiftFn) {
            auto* b = new UvShiftToolButton(body);
            b->setObjectName(QString("uvTk%1").arg(label == "Pin" ? "Pin" : label == "Pin Tool" ? "PinTool" : label == "Invert Pinning" ? "InvertPin" : label == "Unpin" ? "Unpin" : "UnpinAll"));
            b->setText(label);
            b->setIcon(uv_icon(tk_icon_kind(label), 16));
            b->setIconSize(QSize(16, 16));
            b->setToolButtonStyle(Qt::ToolButtonTextBesideIcon);
            b->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
            b->setFixedHeight(22);
            b->setToolTip(tk_tip(label));
            b->setProperty("uvPinRole", role);
            b->shift_fn = std::move(shiftFn);
            connect(b, &QToolButton::clicked, this, std::move(fn));
            return b;
        };
        auto* pin = option_btn("Pin", "pin", cmd("polyPinUV", QJsonObject{{"value", 1.0}}), [this] { show_pin_options(); });
        auto* pinTool = option_btn("Pin Tool", "pinTool", [this] { canvas_->set_tool("brush:pin"); Host::get()->poke(); }, [this] { show_pin_tool_settings(); });
        pinTool->setCheckable(true);
        auto* invert = option_btn("Invert Pinning", "invert", cmd("polyPinUV", QJsonObject{{"value", 1.0}, {"unpinned", true}}), {});
        auto* unpin = option_btn("Unpin", "unpin", cmd("polyPinUV", QJsonObject{{"value", 0.0}}), {});
        auto* unpinAll = option_btn("Unpin All", "unpinAll", [this] {
            QJsonArray meshes;
            for (const QString& m : canvas_->mesh_paths()) meshes.append(m);
            if (meshes.isEmpty()) return;
            exec("polyPinUV", QJsonObject{{"args", meshes}, {"operation", 2}});
            Host::get()->poke();
        }, {});
        g->addWidget(pin, 0, 0);
        g->addWidget(pinTool, 0, 1);
        g->addWidget(invert, 1, 0);
        g->addWidget(unpin, 2, 0);
        g->addWidget(unpinAll, 2, 1);
    }

    // Select By Type.
    auto by_type = [this](const QString& type, const QString& mode) {
        return [this, type, mode] {
            QJsonArray meshes;
            for (const QString& m : canvas_->mesh_paths()) meshes.append(m);
            if (meshes.isEmpty()) return;
            const QJsonArray got = ask("texSelectByType", QJsonObject{{"args", meshes}, {"type", type}}).toArray();
            exec("select", got.isEmpty() ? QJsonObject{{"args", meshes}} : QJsonObject{{"args", got}});
            canvas_->set_mode(mode);
            Host::get()->poke();
        };
    };
    buttons(fold(v, "Select By Type", body, true), {{"Back-Facing", by_type("backFacing", "face")},
                                                    {"Front-Facing", by_type("frontFacing", "face")},
                                                    {"Overlapping", select_faces("polyUVOverlap", {{"overlappingComponents", true}})},
                                                    {"Non-Overlapping", select_faces("polyUVOverlap", {{"nonOverlappingComponents", true}})},
                                                    {"Texture Borders", by_type("textureBorders", "uv")},
                                                    {"Unmapped", by_type("unmapped", "face")}});

    // Soft Selection: the switch and falloff curve are shared with the views, while the radius is the UV Editor's own
    // UV-space radius (softSelectUVDistance); the fields grey out while Soft Select is off.
    {
        QWidget* body = fold(v, "Soft Selection", body, true);
        auto* v = new QVBoxLayout(body);
        v->setContentsMargins(4, 4, 4, 4);
        v->setSpacing(3);
        auto* top = new QHBoxLayout();
        top->addWidget(new QLabel("Soft Select:", body));
        auto* soft = new QCheckBox(body);
        soft->setObjectName("uvTkSoftSelect");
        const bool soft_on = ask("softSelect", QJsonObject{{"query", true}, {"queried", QJsonArray{"softSelectEnabled"}}}).toInt() != 0;
        soft->setChecked(soft_on);
        top->addWidget(soft);
        top->addStretch(1);
        v->addLayout(top);
        auto* row = new QHBoxLayout();
        auto* mode = new QComboBox(body);
        mode->setObjectName("uvTkSoftFalloffMode");
        no_stray_wheel(mode);
        mode->addItems({"Volume", "Surface", "Global", "Object"});
        const int soft_mode = ask("softSelect", QJsonObject{{"query", true}, {"queried", QJsonArray{"softSelectFalloff"}}}).toInt();
        mode->setCurrentIndex(std::clamp(soft_mode, 0, 3));
        auto* radius = number(ask("softSelect", QJsonObject{{"query", true}, {"queried", QJsonArray{"softSelectUVDistance"}}}).toDouble(0.5), 0.0, 1000.0, body);
        radius->setObjectName("uvTkSoftRadius");
        radius->setDecimals(4);
        row->addWidget(mode, 1);
        row->addWidget(radius);
        v->addLayout(row);
        connect(mode, &QComboBox::activated, this, [this](int i) {
            exec("softSelect", QJsonObject{{"softSelectFalloff", i}});
            canvas_->refresh_soft();
            sync_toolkit_controls();
            Host::get()->poke();
        });
        connect(radius, &QDoubleSpinBox::editingFinished, this, [this, radius] {
            exec_quiet("softSelect", QJsonObject{{"softSelectUVDistance", radius->value()}});
            canvas_->refresh_soft();
            Host::get()->poke();
        });
        connect(radius, QOverload<double>::of(&QDoubleSpinBox::valueChanged), this, [this](double v) {
            if (!this->isVisible()) return;
            exec_quiet("softSelect", QJsonObject{{"softSelectUVDistance", v}});
            canvas_->refresh_soft();
            Host::get()->poke();
        });
        std::function<void()> reload;
        QWidget* curve = falloff_curve(body, &reload, [this] {
            canvas_->refresh_soft();
            sync_toolkit_controls();
            Host::get()->poke();
        });
        curve->setObjectName("uvTkSoftCurve");
        curve->setFixedHeight(90);
        v->addWidget(curve);
        soft_curve_reload_ = reload;
        auto* reset = new QPushButton("Reset Curve", body);
        reset->setObjectName("uvTkSoftResetCurve");
        reset->setStyleSheet("QPushButton { text-align: center; }");
        connect(reset, &QPushButton::clicked, this, [this, reload] {
            exec_quiet("softSelectCurve", QJsonObject{{"preset", "Smooth"}});
            if (reload) reload();
            canvas_->refresh_soft();
            sync_toolkit_controls();
            Host::get()->poke();
        });
        v->addWidget(reset);
        auto enable_all = [mode, radius, curve, reset](bool on) {
            mode->setEnabled(on);
            radius->setEnabled(on);
            curve->setEnabled(on);
            reset->setEnabled(on);
        };
        enable_all(soft_on);
        connect(soft, &QCheckBox::toggled, this, [this, enable_all](bool on) {
            enable_all(on);
            exec("softSelect", QJsonObject{{"softSelectEnabled", on ? 1 : 0}});
            canvas_->refresh_soft();
            Host::get()->poke();
        });
    }
    }

    // Transform, as the reference's: Pivot, Move with its nudge pad and Tools, Rotate, Scale and Texel Density.
    {
        QWidget* body = fold(page, "Transform", w, true);
        auto* v = new QVBoxLayout(body);
        v->setContentsMargins(2, 2, 2, 4);
        v->setSpacing(3);
        auto make_sub = [&](const QString& title, bool top_label = false, int left_inset = 0, int gap = 8) {
            auto* sub = subarea(body);
            auto* row = new QHBoxLayout(sub);
            row->setContentsMargins(4 + left_inset, 5, 4, 5);
            row->setSpacing(gap);
            auto* label = new QLabel(title, sub);
            label->setFixedWidth(60);
            label->setAlignment(top_label ? (Qt::AlignHCenter | Qt::AlignTop) : Qt::AlignCenter);
            if (top_label) label->setContentsMargins(0, 2, 0, 0);
            label->setStyleSheet("QLabel { background: transparent; color: #d0d0d0; }");
            auto* content = new QVBoxLayout();
            content->setSpacing(3);
            row->addWidget(label, 0, top_label ? Qt::AlignTop : Qt::AlignVCenter);
            row->addLayout(content, 1);
            v->addWidget(sub);
            return content;
        };

        // Pivot: the nine places on the selection or the UV area, and Edit Pivot / Reset.
        QVBoxLayout* pv = make_sub("Pivot", true, 3, 0);
        auto* prow = new QHBoxLayout();
        auto* grid9 = new QGridLayout();
        grid9->setSpacing(2);
        auto* where = new QButtonGroup(body);
        for (int i = 0; i < 9; ++i) {
            auto* r = new QRadioButton(body);
            r->setObjectName(QString("uvTkPivot%1").arg(i));
            r->setFixedSize(17, 17);
            r->setChecked(i == canvas_->pivot_preset());
            where->addButton(r, i);
            grid9->addWidget(r, i / 3, i % 3);
            connect(r, &QRadioButton::toggled, this, [this, i](bool on) {
                if (on && canvas_->pivot_preset() != i) canvas_->set_pivot_preset(i);
            });
        }
        prow->addLayout(grid9);
        prow->addSpacing(4);
        auto* about = new QVBoxLayout();
        about->setSpacing(1);
        auto* on_sel = new QRadioButton("Selection", body);
        auto* on_area = new QRadioButton("UV Area:", body);
        on_sel->setObjectName("uvTkPivotOnSelection");
        on_area->setObjectName("uvTkPivotOnArea");
        on_sel->setChecked(!canvas_->pivot_use_uv_area());
        on_area->setChecked(canvas_->pivot_use_uv_area());
        auto* boundary = new QButtonGroup(body);
        boundary->addButton(on_sel);
        boundary->addButton(on_area);
        auto* uvArea = new QGridLayout();
        uvArea->setSpacing(1);
        auto spin = [&](int val, const QString& tip, const QString& name) {
            auto* sp = new QSpinBox(body);
            sp->setObjectName(name);
            sp->setRange(-100, 100);
            sp->setValue(val);
            sp->setFixedSize(24, 18);
            sp->setButtonSymbols(QAbstractSpinBox::NoButtons);
            sp->setStyleSheet("QSpinBox { background: #333; color: #cfcfcf; border: none; padding: 0; }");
            sp->setToolTip(tip);
            return sp;
        };
        const QRectF initialArea = canvas_->pivot_area();
        auto* au0 = spin(int(std::lround(initialArea.left())), "Minimum U", "uvTkPivotAreaU0");
        auto* au1 = spin(int(std::lround(initialArea.right())), "Maximum U", "uvTkPivotAreaU1");
        auto* av0 = spin(int(std::lround(initialArea.bottom())), "Minimum V", "uvTkPivotAreaV0");
        auto* av1 = spin(int(std::lround(initialArea.top())), "Maximum V", "uvTkPivotAreaV1");
        uvArea->addWidget(new QLabel("U:", body), 0, 0);
        uvArea->addWidget(au0, 0, 1);
        uvArea->addWidget(au1, 0, 2);
        uvArea->addWidget(new QLabel("V:", body), 1, 0);
        uvArea->addWidget(av0, 1, 1);
        uvArea->addWidget(av1, 1, 2);
        about->addWidget(on_sel);
        about->addWidget(on_area);
        about->addLayout(uvArea);
        prow->addLayout(about, 1);
        pv->addLayout(prow);
        auto enable_area = [au0, au1, av0, av1](bool on) {
            for (QSpinBox* sp : {au0, au1, av0, av1}) sp->setEnabled(on);
        };
        enable_area(on_area->isChecked());
        auto apply_area = [this, au0, au1, av0, av1] {
            double u0 = au0->value(), u1 = au1->value(), v0 = av0->value(), v1 = av1->value();
            if (u1 < u0) std::swap(u0, u1);
            if (v1 < v0) std::swap(v0, v1);
            canvas_->set_pivot_area(QRectF(QPointF(u0, v0), QPointF(u1, v1)));
        };
        for (QSpinBox* sp : {au0, au1, av0, av1})
            connect(sp, QOverload<int>::of(&QSpinBox::valueChanged), this, [this, on_area, apply_area](int) {
                if (on_area->isChecked()) apply_area();
            });
        connect(on_sel, &QRadioButton::toggled, this, [this, enable_area](bool on) {
            enable_area(!on);
            if (on) canvas_->set_pivot_use_uv_area(false);
        });
        connect(on_area, &QRadioButton::toggled, this, [this, enable_area, apply_area](bool on) {
            enable_area(on);
            if (on) { apply_area(); canvas_->set_pivot_use_uv_area(true); }
        });
        auto pivot = [this]() -> QPointF { return canvas_->pivot(); };
        auto* pivot_buttons = new QHBoxLayout();
        auto* edit_pivot = new QPushButton("Edit Pivot", body);
        edit_pivot->setObjectName("uvTkEditPivot");
        edit_pivot->setCheckable(true);
        edit_pivot->setChecked(canvas_->editing_pivot);
        edit_pivot->setToolTip("Activate pivot editing mode (D)");
        auto* reset_pivot = new QPushButton("Reset", body);
        reset_pivot->setObjectName("uvTkResetPivot");
        reset_pivot->setToolTip("Reset pivot position");
        connect(edit_pivot, &QPushButton::toggled, this, [this](bool on) {
            if (canvas_->editing_pivot != on) canvas_->set_editing_pivot(on);
            canvas_->setFocus();
            canvas_->update();
        });
        connect(canvas_, &UvCanvas::editingPivotChanged, edit_pivot, [edit_pivot](bool on) {
            if (edit_pivot->isChecked() == on) return;
            QSignalBlocker hold(edit_pivot);
            edit_pivot->setChecked(on);
        });
        connect(reset_pivot, &QPushButton::clicked, this, [this] { canvas_->reset_pivot(); });
        connect(canvas_, &UvCanvas::pivotChanged, body, [this, where, on_sel, on_area, au0, au1, av0, av1] {
            if (QAbstractButton* b = where->button(canvas_->pivot_preset())) {
                if (!b->isChecked()) {
                    QSignalBlocker hold(b);
                    b->setChecked(true);
                }
            }
            const bool areaOn = canvas_->pivot_use_uv_area();
            if (on_area->isChecked() != areaOn) { QSignalBlocker h(on_area); on_area->setChecked(areaOn); }
            if (on_sel->isChecked() == areaOn) { QSignalBlocker h(on_sel); on_sel->setChecked(!areaOn); }
            const QRectF a = canvas_->pivot_area();
            const int vals[4] = {int(std::lround(a.left())), int(std::lround(a.right())), int(std::lround(a.bottom())), int(std::lround(a.top()))};
            QSpinBox* spins[4] = {au0, au1, av0, av1};
            for (int i = 0; i < 4; ++i) {
                if (spins[i]->value() == vals[i]) continue;
                QSignalBlocker h(spins[i]);
                spins[i]->setValue(vals[i]);
            }
        });
        for (QPushButton* b : {edit_pivot, reset_pivot}) {
            b->setFixedSize(80, 20);
            b->setStyleSheet("QPushButton { background: #5d5d5d; color: #eeeeee; border: none; padding: 0; }"
                             "QPushButton:hover { background: #666666; } QPushButton:checked { background: #5285a6; color: #ffffff; }");
        }
        pivot_buttons->setSpacing(2);
        pivot_buttons->addWidget(edit_pivot);
        pivot_buttons->addWidget(reset_pivot);
        pivot_buttons->addStretch(1);
        pv->addLayout(pivot_buttons);

        // Move: U/V fields, the reference's 3x3 direction pad (corner brackets, cardinal chevrons, preset triangle,
        // factor field), Step Snap, Retain component spacing and Distribute.
        QVBoxLayout* mv = make_sub("Move", true, 3, 0);
        auto* moveBody = new QWidget(body);
        moveBody->setObjectName("uvTkMoveBody");
        moveBody->setFixedHeight(180);
        auto* moveIcons = new UvMoveIcons(moveBody);
        moveIcons->setGeometry(0, 0, 190, 180);

        QFont fieldFont = font();
        fieldFont.setPointSizeF(8.0);
        const QPointF sc = canvas_->display_center();
        auto* mu = number(sc.x(), -1000.0, 1000.0, moveBody);
        auto* mvField = number(sc.y(), -1000.0, 1000.0, moveBody);
        for (QDoubleSpinBox* sp : {mu, mvField}) {
            sp->setDecimals(4);
            sp->setSingleStep(0.1);
            sp->setFixedSize(48, 20);
            sp->setFont(fieldFont);
            sp->setAlignment(Qt::AlignLeft | Qt::AlignVCenter);
            sp->setStyleSheet("QDoubleSpinBox { background: #000000; color: #e4e4e4; border: none; border-radius: 2px; padding: 0px 3px; }");
        }
        mu->setObjectName("uvTkMoveU");
        mvField->setObjectName("uvTkMoveV");
        mu->setGeometry(17, 3, 48, 20);
        mvField->setGeometry(17, 32, 48, 20);
        auto* lu = new QLabel("U", moveBody);
        auto* lv = new QLabel("V", moveBody);
        for (QLabel* l : {lu, lv}) {
            l->setAlignment(Qt::AlignCenter);
            l->setStyleSheet("QLabel { background: transparent; color: #d0d0d0; }");
        }
        lu->setGeometry(0, 2, 16, 20);
        lv->setGeometry(0, 31, 16, 20);

        const QString moveCtx = "texMoveContext";
        auto read_ctx_bool = [moveCtx](const char* flag, bool def) { return uv_ctx_bool(moveCtx, flag, def); };
        auto read_ctx_float = [moveCtx](const char* flag, double def) { return uv_ctx_float(moveCtx, flag, def); };
        auto set_move_ctx = [moveCtx](const QJsonObject& flags) { uv_set_ctx(moveCtx, flags); };
        uv_init_float_opt("polyNudgeUVFactor", 0.10);
        const double moveFactor = uv_float_opt("polyNudgeUVFactor", 0.10);
        auto* factor = number(moveFactor > 0.0 ? moveFactor : 0.10, 0.0001, 1000.0, moveBody);
        factor->setObjectName("uvTkMoveFactor");
        factor->setDecimals(4);
        factor->setFixedSize(38, 20);
        factor->setFont(fieldFont);
        factor->setAlignment(Qt::AlignCenter);
        factor->setStyleSheet("QDoubleSpinBox { background: #2b2b2b; color: #e4e4e4; border: none; border-radius: 2px; padding: 0px 1px; }");
        factor->setGeometry(117, 32, 38, 20);
        factor->setToolTip("Move value\nRMB: Save current value as a preset");
        connect(factor, &QDoubleSpinBox::valueChanged, this, [](double v) {
            exec_quiet("optionVar", QJsonObject{{"floatValue", QJsonArray{"polyNudgeUVFactor", v}}});
        });

        auto* retain = new UvCheckBox("Retain component spacing", moveBody);
        retain->setObjectName("uvTkRetainSpacing");
        retain->setChecked(read_ctx_bool("snapComponentsRelative", true));
        retain->setGeometry(1, 128, 190, 18);
        retain->setToolTip("Retain spacing between components when moving with snapping enabled");
        connect(retain, &QCheckBox::toggled, this, [set_move_ctx](bool on) { set_move_ctx(QJsonObject{{"snapComponentsRelative", on}}); });

        // U/V fields show the selection bounding-box center; editing one axis moves only that axis to the value.
        auto commit_uv_field = [this, mu, mvField, retain](bool is_u) {
            const QRectF b = canvas_->selection_bounds();
            if (!canvas_->has_selection()) return;
            const double current = is_u ? b.center().x() : b.center().y();
            const double target = is_u ? mu->value() : mvField->value();
            const double delta = target - current;
            if (std::abs(delta) < 1e-12) return;
            const QJsonArray t = canvas_->targets();
            if (t.isEmpty()) return;
            QJsonObject call{{"args", t}};
            const bool keep = retain->isChecked();
            if (keep) {
                call[is_u ? "u" : "v"] = delta;
                call["relative"] = true;
            } else {
                call[is_u ? "u" : "v"] = target;
                call["relative"] = false;
            }
            exec("polyEditUV", call);
            if (canvas_->has_pivot) {
                QPointF p = canvas_->pivot_uv;
                if (keep) {
                    if (is_u) p.rx() += delta; else p.ry() += delta;
                } else {
                    if (is_u) p.rx() = target; else p.ry() = target;
                }
                canvas_->set_pivot(p);
            }
            Host::get()->poke();
            QSignalBlocker h1(mu), h2(mvField);
            const QPointF center = b.center();
            mu->setValue(is_u ? target : center.x());
            mvField->setValue(is_u ? center.y() : target);
        };
        connect(mu, &QDoubleSpinBox::editingFinished, this, [commit_uv_field] { commit_uv_field(true); });
        connect(mvField, &QDoubleSpinBox::editingFinished, this, [commit_uv_field] { commit_uv_field(false); });

        body->setProperty("moveSnapOn", false);
        body->setProperty("moveStep", 0.10);
        auto do_move = [this, retain](double du, double dv) {
            if (std::abs(du) < 1e-12 && std::abs(dv) < 1e-12) return;
            const QJsonArray t = canvas_->targets();
            if (t.isEmpty()) return;
            const QRectF b = canvas_->selection_bounds();
            const bool valid = canvas_->has_selection();
            const QPointF center = valid ? b.center() : QPointF();
            const bool keep = retain->isChecked();
            QJsonObject call{{"args", t}};
            if (keep || !valid) {
                call["u"] = du;
                call["v"] = dv;
                call["relative"] = true;
            } else {
                call["relative"] = false;
                const bool ux = std::abs(du) >= 1e-12;
                const bool vy = std::abs(dv) >= 1e-12;
                if (ux) call["u"] = center.x() + du;
                if (vy) call["v"] = center.y() + dv;
            }
            exec("polyEditUV", call);
            if (canvas_->has_pivot) {
                QPointF p = canvas_->pivot_uv;
                if (keep || !valid) {
                    p += QPointF(du, dv);
                } else {
                    if (std::abs(du) >= 1e-12) p.rx() = center.x() + du;
                    if (std::abs(dv) >= 1e-12) p.ry() = center.y() + dv;
                }
                canvas_->set_pivot(p);
            }
            Host::get()->poke();
        };
        struct PadButton { QRect rect; const char* tip; int dx, dy; };
        for (PadButton pb : {PadButton{QRect(72, 1, 26, 26), "Move up-left along UV", -1, 1},
                             PadButton{QRect(115, 1, 26, 26), "Move up along V (Up arrow)", 0, 1},
                             PadButton{QRect(158, 1, 26, 26), "Move up-right along UV", 1, 1},
                             PadButton{QRect(71, 31, 26, 26), "Move left along U (Left arrow)", -1, 0},
                             PadButton{QRect(160, 31, 26, 26), "Move right along U (Right arrow)", 1, 0},
                             PadButton{QRect(72, 60, 26, 26), "Move down-left along UV", -1, -1},
                             PadButton{QRect(115, 60, 26, 26), "Move down along V (Down arrow)", 0, -1},
                             PadButton{QRect(158, 60, 26, 26), "Move down-right along UV", 1, -1}}) {
            auto* b = new QToolButton(moveBody);
            b->setGeometry(pb.rect);
            b->setAutoRaise(true);
            b->setFocusPolicy(Qt::NoFocus);
            b->setStyleSheet("QToolButton { background: transparent; border: none; } QToolButton:hover { background: rgba(255,255,255,16); }");
            b->setToolTip(pb.tip);
            const double dx = pb.dx, dy = pb.dy;
            connect(b, &QToolButton::clicked, this, [do_move, factor, dx, dy] {
                const double f = factor->value();
                do_move(dx * f, dy * f);
            });
        }
        auto* factorPopup = new QToolButton(moveBody);
        factorPopup->setGeometry(98, 30, 17, 22);
        factorPopup->setAutoRaise(true);
        factorPopup->setFocusPolicy(Qt::NoFocus);
        factorPopup->setStyleSheet("QToolButton { border: none; background: transparent; } QToolButton::menu-indicator { image: none; }");
        factorPopup->setToolTip("Load a default or saved preset");
        auto* presets = new QMenu(factorPopup);
        for (double v : {1.0, 0.1, 0.01}) {
            QAction* a = presets->addAction(QString::number(v, 'f', 4));
            connect(a, &QAction::triggered, this, [factor, v] { factor->setValue(v); });
        }
        factorPopup->setMenu(presets);
        factorPopup->setPopupMode(QToolButton::InstantPopup);
        // Arrow keys nudge by the current move value, as the reference's pick-walk does in the UV panel.
        connect(canvas_, &UvCanvas::nudgeRequested, this, [do_move, factor](int dx, int dy) {
            const double f = factor->value();
            do_move(dx * f, dy * f);
        });

        // Step Snap row: width 58 + 16 + 60/58 + 44/42 as in the reference form layout.
        mv->addSpacing(4);
        auto* stepRow = new QWidget(moveBody);
        stepRow->setGeometry(0, 97, 190, 20);
        auto* stepLabel = new QLabel("Step Snap:", stepRow);
        stepLabel->setGeometry(3, 0, 62, 20);
        stepLabel->setAlignment(Qt::AlignLeft | Qt::AlignVCenter);
        stepLabel->setStyleSheet("QLabel { background: transparent; color: #d0d0d0; }");
        auto* move_snap_selector = new UvStepSnapSelector(stepRow, "uvTkMoveSnapToggle", "uvTkMoveSnapMode", "Move components in increments (J)");
        move_snap_selector->setGeometry(60, 0, 78, 20);
        auto* move_snap_toggle = move_snap_selector->toggle();
        auto* move_snap = move_snap_selector->mode();
        auto* move_step = number(0.10, 0.0, 1000.0, stepRow);
        move_step->setObjectName("uvTkMoveStep");
        move_step->setDecimals(2);
        move_step->setAlignment(Qt::AlignLeft | Qt::AlignVCenter);
        move_step->setGeometry(142, 0, 42, 19);
        move_step->setStyleSheet("QDoubleSpinBox { background: #404040; color: #d0d0d0; border: none; border-radius: 1px; padding: 0px 0px 0px 3px; }"
                                 "QDoubleSpinBox:disabled { color: #7c7c7c; }");
        const bool moveSnapOn = read_ctx_bool("snap", false);
        const double moveSnapValue = read_ctx_float("snapValue", 0.10);
        body->setProperty("moveSnapOn", moveSnapOn);
        body->setProperty("moveStep", moveSnapValue > 0 ? moveSnapValue : 0.10);
        move_snap->setText(moveSnapOn ? "On" : "Off");
        move_step->setValue(moveSnapValue > 0 ? moveSnapValue : 0.10);
        move_step->setEnabled(moveSnapOn);
        auto* moveSnapMenu = new QMenu(move_snap_toggle);
        auto set_move_snap = [body, move_snap, move_step, set_move_ctx](bool on) {
            body->setProperty("moveSnapOn", on);
            move_snap->setText(on ? "On" : "Off");
            move_step->setEnabled(on);
            set_move_ctx(QJsonObject{{"snap", on}});
        };
        connect(moveSnapMenu->addAction("Off"), &QAction::triggered, this, [set_move_snap] { set_move_snap(false); });
        connect(moveSnapMenu->addAction("On"), &QAction::triggered, this, [set_move_snap] { set_move_snap(true); });
        move_snap_toggle->setMenu(moveSnapMenu);
        move_snap_toggle->setPopupMode(QToolButton::InstantPopup);
        connect(move_step, &QDoubleSpinBox::valueChanged, this, [body, set_move_ctx](double v) {
            body->setProperty("moveStep", v);
            set_move_ctx(QJsonObject{{"snapValue", v}});
        });

        auto* distRow = new QWidget(moveBody);
        distRow->setGeometry(0, 153, 190, 22);
        auto make_toggle = [&](QWidget* parent, const QString& text, const QString& tip, bool checked) {
            auto* b = new QToolButton(parent);
            b->setText(text);
            b->setCheckable(true);
            b->setChecked(checked);
            b->setFixedSize(30, 22);
            b->setToolTip(tip);
            b->setStyleSheet("QToolButton { background: #5d5d5d; color: #d0d0d0; border: none; border-radius: 2px; }"
                             "QToolButton:hover { background: #666666; } QToolButton:checked { background: #5285a6; color: #ffffff; }");
            return b;
        };
        auto* distU = make_toggle(distRow, "U", "Distribute selected UVs evenly along U", true);
        auto* distV = make_toggle(distRow, "V", "Distribute selected UVs evenly along V", false);
        auto* distGroup = new QButtonGroup(distRow);
        distGroup->addButton(distU);
        distGroup->addButton(distV);
        auto* dist_btn = tool_btn(distRow, "Distribute", [this, distU] {
            run("texDistributeUVs", QJsonObject{{"direction", distU->isChecked() ? "u" : "v"}});
            Host::get()->poke();
        });
        dist_btn->setStyleSheet("QToolButton { background: #5d5d5d; color: #d0d0d0; border: none; border-radius: 2px; text-align: left; padding: 1px 3px; }"
                                "QToolButton:hover { background: #666666; }");
        dist_btn->setToolTip("Distribute selected UVs evenly along either the U or V axis");
        dist_btn->setGeometry(1, 1, 82, 20);
        distU->setGeometry(85, 0, 30, 22);
        distV->setGeometry(116, 0, 30, 22);
        mv->addWidget(moveBody);
        moveIcons->lower();

        // The Transform > Tools subframe, collapsed until opened.
        auto* toolsWrap = new QWidget(body);
        auto* toolsLayout = new QVBoxLayout(toolsWrap);
        toolsLayout->setContentsMargins(0, 2, 0, 0);
        toolsLayout->setSpacing(2);
        QWidget* toolsBody = fold(toolsLayout, "Tools", toolsWrap, true);
        auto* tg = new QGridLayout(toolsBody);
        tg->setContentsMargins(2, 2, 2, 4);
        tg->setSpacing(2);
        tg->addWidget(tool_btn(toolsBody, "Grab", [this] { canvas_->set_tool("brush:grab"); }), 0, 0);
        tg->addWidget(tool_btn(toolsBody, "Lattice", [this] { canvas_->set_tool("lattice"); }), 0, 1);
        tg->addWidget(tool_btn(toolsBody, "Pinch", [this] { canvas_->set_tool("brush:pinch"); }), 1, 0);
        tg->addWidget(tool_btn(toolsBody, "Smear", [this] { canvas_->set_tool("brush:smear"); }), 1, 1);
        tg->addWidget(tool_btn(toolsBody, "Symmetrize", [this] { symmetrize(); }), 2, 0);
        mv->addWidget(toolsWrap);

        // Rotate.
        QVBoxLayout* rv = make_sub("Rotate", true);
        auto* rotateRow = new QHBoxLayout();
        rotateRow->setSpacing(3);
        auto* rotatePreset = new QToolButton(body);
        rotatePreset->setText(QString::fromUtf8("\u25be"));
        rotatePreset->setFixedSize(15, 24);
        rotatePreset->setAutoRaise(true);
        auto* rotateMenu = new QMenu(rotatePreset);
        for (double v : {15.0, 45.0, 90.0, 180.0})
            rotateMenu->addAction(QString::number(v, 'f', 4));
        rotatePreset->setMenu(rotateMenu);
        rotatePreset->setPopupMode(QToolButton::InstantPopup);
        rotatePreset->setStyleSheet("QToolButton::menu-indicator { image: none; }");
        uv_init_float_opt("polyRotateUVAngle", 90.0);
        const double rotateAngle = uv_float_opt("polyRotateUVAngle", 90.0);
        auto* angle = number(rotateAngle, -360.0, 360.0, body);
        angle->setDecimals(4);
        angle->setFixedWidth(60);
        angle->setFixedHeight(22);
        angle->setStyleSheet("QDoubleSpinBox { background: #2b2b2b; color: #e4e4e4; border: none; padding: 1px 3px; }");
        rotatePreset->setToolTip("Load a default or saved preset");
        angle->setToolTip("Rotate value (RMB to save current value as a preset)");
        connect(angle, &QDoubleSpinBox::valueChanged, this, [](double v) {
            exec_quiet("optionVar", QJsonObject{{"floatValue", QJsonArray{"polyRotateUVAngle", v}}});
        });
        auto* ccw = new QToolButton(body);
        ccw->setObjectName("uvTkRotateCcw");
        ccw->setIcon(uv_icon("tk_rotate_ccw", 20));
        ccw->setIconSize(QSize(20, 20));
        ccw->setFixedSize(24, 22);
        ccw->setAutoRaise(true);
        ccw->setToolTip("Rotate counterclockwise using rotate value\nMMB: Rotate 45 degrees CCW\nRMB: Rotate 15 degrees CCW");
        auto* cw = new QToolButton(body);
        cw->setObjectName("uvTkRotateCw");
        cw->setIcon(uv_icon("tk_rotate_cw", 20));
        cw->setIconSize(QSize(20, 20));
        cw->setFixedSize(24, 22);
        cw->setAutoRaise(true);
        cw->setToolTip("Rotate clockwise using rotate value\nMMB: Rotate 45 degrees CW\nRMB: Rotate 15 degrees CW");
        for (int i = 0; i < rotateMenu->actions().size(); ++i) {
            double val = (i == 0 ? 15.0 : i == 1 ? 45.0 : i == 2 ? 90.0 : 180.0);
            connect(rotateMenu->actions().at(i), &QAction::triggered, this, [angle, val] { angle->setValue(val); });
        }
        angle->setObjectName("uvTkRotateValue");
        rotateRow->addWidget(rotatePreset);
        rotateRow->addWidget(angle);
        rotateRow->addSpacing(4);
        rotateRow->addWidget(ccw);
        rotateRow->addWidget(cw);
        rotateRow->addStretch(1);
        rv->addLayout(rotateRow);
        auto* rotStepRow = new QHBoxLayout();
        rotStepRow->setSpacing(0);
        auto* rotStepLabel = new QLabel("Step Snap:", body);
        rotStepLabel->setFixedWidth(60);
        rotStepLabel->setAlignment(Qt::AlignLeft | Qt::AlignVCenter);
        rotStepLabel->setStyleSheet("QLabel { background: transparent; color: #d0d0d0; }");
        rotStepRow->addWidget(rotStepLabel);
        auto* rot_snap_selector = new UvStepSnapSelector(body, "uvTkRotateSnapToggle", "uvTkRotateSnapMode", "Rotate components in increments (J)");
        auto* rot_snap_toggle = rot_snap_selector->toggle();
        auto* rot_snap = rot_snap_selector->mode();
        rotStepRow->addWidget(rot_snap_selector);
        const bool rotSnapOn = uv_ctx_bool("texRotateContext", "snap", false);
        const double rotSnapVal = uv_ctx_float("texRotateContext", "snapValue", 15.0);
        rot_snap->setText(rotSnapOn ? "On" : "Off");
        auto* rot_step = number(rotSnapVal > 0 ? rotSnapVal : 15.0, 0.0, 360.0, body);
        rot_step->setObjectName("uvTkRotateStep");
        rot_step->setDecimals(2);
        rot_step->setFixedSize(42, 19);
        rot_step->setStyleSheet("QDoubleSpinBox { background: #404040; color: #d0d0d0; border: none; border-radius: 1px; padding: 0px 0px 0px 3px; }"
                                "QDoubleSpinBox:disabled { color: #7c7c7c; }");
        rot_step->setEnabled(rotSnapOn);
        rotStepRow->addSpacing(4);
        rotStepRow->addWidget(rot_step);
        rotStepRow->addStretch(1);
        rv->addLayout(rotStepRow);
        auto* rotSnapMenu = new QMenu(rot_snap_toggle);
        auto set_rot_snap = [rot_snap, rot_step](bool on) {
            rot_snap->setText(on ? "On" : "Off");
            rot_step->setEnabled(on);
            uv_set_ctx("texRotateContext", QJsonObject{{"snap", on}});
        };
        connect(rotSnapMenu->addAction("Off"), &QAction::triggered, this, [set_rot_snap] { set_rot_snap(false); });
        connect(rotSnapMenu->addAction("On"), &QAction::triggered, this, [set_rot_snap] { set_rot_snap(true); });
        rot_snap_toggle->setMenu(rotSnapMenu);
        rot_snap_toggle->setPopupMode(QToolButton::InstantPopup);
        connect(rot_step, &QDoubleSpinBox::valueChanged, this, [](double v) {
            uv_set_ctx("texRotateContext", QJsonObject{{"snapValue", v}});
        });
        auto turn = [this, pivot, angle, rot_step](double sign) {
            const QPointF c = pivot();
            if (c.x() < -1e8) return;
            double a = sign * angle->value();
            if (uv_ctx_bool("texRotateContext", "snap", false)) {
                const double st = uv_ctx_float("texRotateContext", "snapValue", rot_step->value());
                if (st > 0) a = std::round(a / st) * st;
            }
            QJsonObject call{{"angle", a}, {"pivotU", c.x()}, {"pivotV", c.y()}};
            const QJsonArray t = canvas_->targets();
            if (!t.isEmpty()) call["args"] = t;
            exec("polyEditUV", call);
            Host::get()->poke();
        };
        connect(ccw, &QToolButton::clicked, this, [turn] { turn(1.0); });
        connect(cw, &QToolButton::clicked, this, [turn] { turn(-1.0); });

        // Scale.
        QVBoxLayout* sv = make_sub("Scale", true);
        auto* scaleRow = new QHBoxLayout();
        scaleRow->setSpacing(3);
        auto* scalePreset = new QToolButton(body);
        scalePreset->setText(QString::fromUtf8("\u25be"));
        scalePreset->setFixedSize(15, 24);
        scalePreset->setAutoRaise(true);
        auto* scaleMenu = new QMenu(scalePreset);
        for (double v : {2.0, 4.0})
            scaleMenu->addAction(QString::number(v, 'f', 4));
        scalePreset->setMenu(scaleMenu);
        scalePreset->setPopupMode(QToolButton::InstantPopup);
        scalePreset->setStyleSheet("QToolButton::menu-indicator { image: none; }");
        scalePreset->setToolTip("Load a default or saved preset");
        uv_init_float_opt("polyScaleUVFactor", 2.0);
        const double scaleFactor = uv_float_opt("polyScaleUVFactor", 2.0);
        auto* factorField = number(scaleFactor, -1000.0, 1000.0, body);
        factorField->setObjectName("uvTkScaleFactor");
        factorField->setDecimals(4);
        factorField->setFixedWidth(60);
        factorField->setFixedHeight(22);
        factorField->setStyleSheet("QDoubleSpinBox { background: #2b2b2b; color: #e4e4e4; border: none; padding: 1px 3px; }");
        factorField->setToolTip("Scale value (RMB to save current value as a preset)");
        connect(factorField, &QDoubleSpinBox::valueChanged, this, [](double v) {
            exec_quiet("optionVar", QJsonObject{{"floatValue", QJsonArray{"polyScaleUVFactor", v}}});
        });
        for (int i = 0; i < scaleMenu->actions().size(); ++i) {
            const double v = i == 0 ? 2.0 : 4.0;
            connect(scaleMenu->actions().at(i), &QAction::triggered, this, [factorField, v] { factorField->setValue(v); });
        }
        auto* scaleBtn = new QToolButton(body);
        scaleBtn->setObjectName("uvTkScaleBtn");
        scaleBtn->setIcon(uv_icon("tk_scale", 20));
        scaleBtn->setIconSize(QSize(20, 20));
        scaleBtn->setFixedSize(24, 22);
        scaleBtn->setAutoRaise(true);
        scaleBtn->setToolTip("Scale using scale value\nRMB: Scale by 0.5000 units");
        auto* scaleU = make_toggle(body, "U", "Scale components uniformly (UV) or non-uniformly (U or V)", true);
        auto* scaleV = make_toggle(body, "V", "Scale components uniformly (UV) or non-uniformly (U or V)", true);
        scaleU->setProperty("uvScaleAxis", 0);
        scaleV->setProperty("uvScaleAxis", 1);
        auto* no_negative = new QCheckBox("Prevent Negative Scale", body);
        no_negative->setObjectName("uvTkPreventNegativeScale");
        no_negative->setChecked(uv_ctx_bool("texScaleContext", "preventNegativeScale", true));
        no_negative->setToolTip("Prevent negative scaling of components (no negative values)");
        connect(no_negative, &QCheckBox::toggled, this, [](bool on) { uv_set_ctx("texScaleContext", QJsonObject{{"preventNegativeScale", on}}); });
        scaleRow->addWidget(scalePreset);
        scaleRow->addWidget(factorField);
        scaleRow->addSpacing(4);
        scaleRow->addWidget(scaleBtn);
        scaleRow->addWidget(scaleU);
        scaleRow->addWidget(scaleV);
        scaleRow->addStretch(1);
        sv->addLayout(scaleRow);
        auto* scaleStepRow = new QHBoxLayout();
        scaleStepRow->setSpacing(0);
        auto* scaleStepLabel = new QLabel("Step Snap:", body);
        scaleStepLabel->setFixedWidth(60);
        scaleStepLabel->setAlignment(Qt::AlignLeft | Qt::AlignVCenter);
        scaleStepLabel->setStyleSheet("QLabel { background: transparent; color: #d0d0d0; }");
        scaleStepRow->addWidget(scaleStepLabel);
        auto* scale_snap_selector = new UvStepSnapSelector(body, "uvTkScaleSnapToggle", "uvTkScaleSnapMode", "Scale components in increments (J)");
        auto* scale_snap_toggle = scale_snap_selector->toggle();
        auto* scale_snap = scale_snap_selector->mode();
        scaleStepRow->addWidget(scale_snap_selector);
        const bool scaleSnapOn = uv_ctx_bool("texScaleContext", "snap", false);
        const double scaleSnapVal = uv_ctx_float("texScaleContext", "snapValue", 1.0);
        scale_snap->setText(scaleSnapOn ? "On" : "Off");
        auto* scale_step = number(scaleSnapVal > 0 ? scaleSnapVal : 1.0, 0.0, 1000.0, body);
        scale_step->setObjectName("uvTkScaleStep");
        scale_step->setDecimals(2);
        scale_step->setFixedSize(42, 19);
        scale_step->setStyleSheet("QDoubleSpinBox { background: #404040; color: #d0d0d0; border: none; border-radius: 1px; padding: 0px 0px 0px 3px; }"
                                  "QDoubleSpinBox:disabled { color: #7c7c7c; }");
        scale_step->setEnabled(scaleSnapOn);
        scaleStepRow->addSpacing(4);
        scaleStepRow->addWidget(scale_step);
        scaleStepRow->addStretch(1);
        sv->addLayout(scaleStepRow);
        auto* scaleSnapMenu = new QMenu(scale_snap_toggle);
        auto set_scale_snap = [scale_snap, scale_step](bool on) {
            scale_snap->setText(on ? "On" : "Off");
            scale_step->setEnabled(on);
            uv_set_ctx("texScaleContext", QJsonObject{{"snap", on}});
        };
        connect(scaleSnapMenu->addAction("Off"), &QAction::triggered, this, [set_scale_snap] { set_scale_snap(false); });
        connect(scaleSnapMenu->addAction("On"), &QAction::triggered, this, [set_scale_snap] { set_scale_snap(true); });
        scale_snap_toggle->setMenu(scaleSnapMenu);
        scale_snap_toggle->setPopupMode(QToolButton::InstantPopup);
        connect(scale_step, &QDoubleSpinBox::valueChanged, this, [](double v) {
            uv_set_ctx("texScaleContext", QJsonObject{{"snapValue", v}});
        });
        sv->addWidget(no_negative);
        connect(scaleBtn, &QToolButton::clicked, this, [this, pivot, factorField, scaleU, scaleV, no_negative, scale_step] {
            const QPointF c = pivot();
            if (c.x() < -1e8) return;
            double f = factorField->value();
            if (uv_ctx_bool("texScaleContext", "snap", false)) {
                const double st = uv_ctx_float("texScaleContext", "snapValue", scale_step->value());
                if (st > 0) {
                    f = 1.0 + std::floor((f - 1.0) / st + 0.5) * st;
                    if (std::abs(f) < 1e-9) f = 1.0;
                }
            }
            if (no_negative->isChecked()) f = std::max(f, 1e-4);
            QJsonObject call{{"scaleU", scaleU->isChecked() ? f : 1.0}, {"scaleV", scaleV->isChecked() ? f : 1.0}, {"pivotU", c.x()}, {"pivotV", c.y()}};
            const QJsonArray t = canvas_->targets();
            if (!t.isEmpty()) call["args"] = t;
            exec("polyEditUV", call);
            Host::get()->poke();
        });
        auto* flipRow = new QHBoxLayout();
        flipRow->setSpacing(2);
        auto* flipU = make_toggle(body, "U", "Flip horizontally", true);
        auto* flipV = make_toggle(body, "V", "Flip vertically", false);
        flipU->setProperty("uvFlipAxis", 0);
        flipV->setProperty("uvFlipAxis", 1);
        auto* flipGroup = new QButtonGroup(body);
        flipGroup->addButton(flipU);
        flipGroup->addButton(flipV);
        auto* flip_btn = tool_btn(body, "Flip", [this, flipU] {
            run("polyFlipUV", QJsonObject{{"flipType", flipU->isChecked() ? 0 : 1}});
            Host::get()->poke();
        });
        flip_btn->setToolTip("Flip components horizontally or vertically according to the selection's pivot location");
        flipRow->addWidget(flip_btn, 1);
        flipRow->addWidget(flipU);
        flipRow->addWidget(flipV);
        sv->addLayout(flipRow);

        // Texel Density: Get reads the selection's, Set scales each shell to it.
        QVBoxLayout* tv = make_sub("Texel\nDensity\n(px/unit)");
        auto* td = number(32.0, 0.001, 100000, body);
        td->setDecimals(4);
        td->setFixedWidth(66);
        auto* map = new QComboBox(body);
        no_stray_wheel(map);
        for (int px : {256, 512, 1024, 2048, 4096, 8192}) map->addItem(QString::number(px), px);
        map->setCurrentIndex(1);
        map->setFixedWidth(74);
        auto* mapLabel = new QLabel("Map Size:", body);
        mapLabel->setToolTip("Set the size of the map used as reference when getting texel density");
        auto* get = new QPushButton("Get", body);
        auto* set = new QPushButton("Set", body);
        get->setFixedWidth(40);
        set->setFixedWidth(40);
        get->setToolTip("Get average texel density from selected faces");
        set->setToolTip("Scale selected UV shells until they match the specified texel density");
        connect(get, &QPushButton::clicked, this, [this, td, map] {
            QJsonObject c{{"mapSize", map->currentData().toInt()}};
            QJsonArray t = canvas_->targets();
            if (!t.isEmpty()) c["args"] = t;
            QJsonValue v = ask("texGetTexelDensity", c);
            if (v.isDouble()) td->setValue(v.toDouble());
        });
        connect(set, &QPushButton::clicked, this, [this, td, map] {
            run("texSetTexelDensity", QJsonObject{{"texelDensity", td->value()}, {"mapSize", map->currentData().toInt()}});
            Host::get()->poke();
        });
        auto* tdRow = new QHBoxLayout();
        tdRow->setSpacing(3);
        tdRow->addWidget(get);
        tdRow->addWidget(td);
        tdRow->addWidget(set);
        tdRow->addStretch(1);
        tv->addLayout(tdRow);
        auto* mapRow = new QHBoxLayout();
        mapRow->setSpacing(3);
        mapRow->addWidget(mapLabel);
        mapRow->addWidget(map);
        mapRow->addStretch(1);
        tv->addLayout(mapRow);
    }

    buttons(fold(page, "Create", w, true), {{"Automatic", cmd("polyAutoProjection")},
                                      {"Normal-Based", cmd("polyProjection", {{"type", "planar"}, {"mapDirection", "n"}})},
                                      {"Cylindrical", cmd("polyProjection", {{"type", "cylindrical"}})},
                                      {"Planar", cmd("polyProjection", {{"type", "planar"}, {"mapDirection", "b"}})},
                                      {"Spherical", cmd("polyProjection", {{"type", "spherical"}})},
                                      {"Best Plane", cmd("polyProjection", {{"type", "planar"}, {"mapDirection", "b"}})},
                                      {"Camera-Based", [this] { camera_projection(); }},
                                      {"Contour Stretch", cmd("polyContourProjection")}},
            {{"Automatic", mappingOptions("auto")}, {"Normal-Based", mappingOptions("normal")},
             {"Cylindrical", mappingOptions("cylindrical")}, {"Planar", mappingOptions("planar")},
             {"Spherical", mappingOptions("spherical")}, {"Camera-Based", mappingOptions("camera")},
             {"Contour Stretch", mappingOptions("contour")}});

    {
        QWidget* body = fold(page, "Cut and Sew", w, true);
        auto* v = new QVBoxLayout(body);
        v->setContentsMargins(2, 2, 2, 4);
        v->setSpacing(2);
        auto* g = new QGridLayout();
        g->setSpacing(2);
        g->addWidget(tool_btn(body, "Auto-Seams", cmd("u3dAutoSeam", QJsonObject{{"splitShells", 0.5}}), mappingOptions("autoseam")), 0, 0);
        g->addWidget(tool_btn(body, "Cut", cmd("polyMapCut")), 1, 0);
        g->addWidget(tool_btn(body, "Cut Tool", [this] { canvas_->set_tool("cut"); }), 1, 1);
        g->addWidget(tool_btn(body, "Create UV Shell", cmd("texCreateShell")), 2, 0);
        g->addWidget(tool_btn(body, "Create Shell (Grid)", cmd("texCreateShell", QJsonObject{{"grid", true}})), 2, 1);
        g->addWidget(tool_btn(body, "Sew", cmd("polyMapSew")), 3, 0);
        g->addWidget(tool_btn(body, "Sew Tool", [this] { canvas_->set_tool("sew"); }), 3, 1);
        v->addLayout(g);
        auto* lastRow = new QHBoxLayout();
        lastRow->setSpacing(2);
        const int stitchType = ask("optionVar", QJsonObject{{"args", QJsonArray{"uvTkStitchType"}}, {"query", true}}).toInt();
        auto* ab = new QToolButton(body);
        ab->setObjectName("uvTkToggle");
        ab->setProperty("uvStitch", 0);
        ab->setText("A to B");
        ab->setCheckable(true);
        ab->setChecked(stitchType == 0);
        ab->setFixedSize(43, 22);
        ab->setToolTip("Select this option to move, rotate and scale the smallest UV shell before stitching to the largest");
        auto* ba = new QToolButton(body);
        ba->setObjectName("uvTkToggle");
        ba->setProperty("uvStitch", 1);
        ba->setText("B to A");
        ba->setCheckable(true);
        ba->setChecked(stitchType == 1);
        ba->setFixedSize(43, 22);
        ba->setToolTip("Select this option to move, rotate and scale the largest UV shell before stitching to the smallest");
        auto* abGroup = new QButtonGroup(body);
        abGroup->addButton(ab);
        abGroup->addButton(ba);
        lastRow->addWidget(tool_btn(body, "Stitch Together", [this, ba] { stitch_together(ba->isChecked()); }), 1);
        lastRow->addWidget(ab);
        lastRow->addWidget(ba);
        v->addLayout(lastRow);
        connect(ab, &QToolButton::toggled, this, [](bool on) {
            if (on) exec("optionVar", QJsonObject{{"intValue", QJsonArray{"uvTkStitchType", 0}}});
        });
        connect(ba, &QToolButton::toggled, this, [](bool on) {
            if (on) exec("optionVar", QJsonObject{{"intValue", QJsonArray{"uvTkStitchType", 1}}});
        });
    }

    {
        QWidget* body = fold(page, "Unfold", w, true);
        auto* v = new QVBoxLayout(body);
        v->setContentsMargins(2, 2, 2, 4);
        v->setSpacing(2);
        auto* g = new QGridLayout();
        g->setSpacing(2);
        g->addWidget(tool_btn(body, "Optimize", cmd("u3dOptimize")), 0, 0);
        g->addWidget(tool_btn(body, "Optimize Tool", [this] { canvas_->set_tool("brush:optimize"); }), 0, 1);
        g->addWidget(tool_btn(body, "Unfold", cmd("u3dUnfold")), 1, 0);
        g->addWidget(tool_btn(body, "Unfold Tool", [this] { canvas_->set_tool("brush:unfold"); }), 1, 1);
        v->addLayout(g);
        auto make_toggle = [&](QWidget* parent, const QString& text, const QString& tip, bool checked) {
            auto* b = new QToolButton(parent);
            b->setObjectName("uvTkToggle");
            b->setText(text);
            b->setCheckable(true);
            b->setChecked(checked);
            b->setFixedSize(28, 22);
            b->setToolTip(tip);
            return b;
        };
        auto* alongRow = new QHBoxLayout();
        alongRow->setSpacing(2);
        auto* uBtn = make_toggle(body, "U", "Unfold UVs using a horizontal constraint", true);
        auto* vBtn = make_toggle(body, "V", "Unfold UVs using a vertical constraint", false);
        auto* ug = new QButtonGroup(body);
        ug->addButton(uBtn);
        ug->addButton(vBtn);
        auto* alongBtn = tool_btn(body, "Unfold Along", [this, uBtn] {
            run("unfold", QJsonObject{{"optimizeAxis", uBtn->isChecked() ? 1 : 2}});
            Host::get()->poke();
        });
        alongBtn->setToolTip("Unfold UVs using a Horizontal (U) or vertical (V) constraint");
        alongRow->addWidget(alongBtn, 1);
        alongRow->addWidget(uBtn);
        alongRow->addWidget(vBtn);
        v->addLayout(alongRow);
        auto* straightRow = new QHBoxLayout();
        straightRow->setSpacing(2);
        auto* tol = number(30.0, 0.0, 90.0, body);
        tol->setDecimals(2);
        tol->setFixedWidth(50);
        tol->setToolTip("Set the maximum angle used for straightening UVs");
        auto* su = make_toggle(body, "U", "Select this option to straighten UV edge loops along U", true);
        auto* sv = make_toggle(body, "V", "Select this option to straighten UV edge loops along V", true);
        auto* straightBtn = tool_btn(body, "Straighten UVs", [this, tol, su, sv] {
            if (!su->isChecked() && !sv->isChecked()) { su->setChecked(true); sv->setChecked(true); }
            run("texStraightenUVs", QJsonObject{{"angle", tol->value()}, {"u", su->isChecked()}, {"v", sv->isChecked()}});
            Host::get()->poke();
        });
        connect(su, &QToolButton::toggled, this, [su, sv](bool on) {
            if (!on && !sv->isChecked()) sv->setChecked(true);
        });
        connect(sv, &QToolButton::toggled, this, [su, sv](bool on) {
            if (!on && !su->isChecked()) su->setChecked(true);
        });
        straightRow->addWidget(straightBtn, 1);
        straightRow->addWidget(tol);
        straightRow->addWidget(su);
        straightRow->addWidget(sv);
        v->addLayout(straightRow);
        v->addWidget(tool_btn(body, "Straighten Shell", cmd("texStraightenShell")));
    }

    // Align and Snap: the six align buttons, Linear Align, nine snap positions with range, and snap tools.
    {
        QWidget* body = fold(page, "Align and Snap", w, true);
        auto* v = new QVBoxLayout(body);
        v->setContentsMargins(2, 2, 2, 4);
        v->setSpacing(3);
        auto make_toggle = [&](QWidget* parent, const QString& text, const QString& tip, bool checked) {
            auto* b = new QToolButton(parent);
            b->setObjectName("uvTkToggle");
            b->setText(text);
            b->setCheckable(true);
            b->setChecked(checked);
            b->setFixedSize(28, 22);
            b->setToolTip(tip);
            return b;
        };
        auto* alignRow = new QHBoxLayout();
        alignRow->setSpacing(2);
        auto* alignLabel = new QLabel("Align", body);
        alignLabel->setFixedWidth(60);
        alignLabel->setAlignment(Qt::AlignCenter);
        alignLabel->setStyleSheet("QLabel { background: transparent; }");
        alignRow->addWidget(alignLabel);
        auto* alignBtns = new QHBoxLayout();
        alignBtns->setSpacing(3);
        struct AlignBtn { const char* kind; const char* tip; const char* to; };
        for (AlignBtn a : {AlignBtn{"tk_align_left", "Align UVs or UV shells along U, to the left/minimum", "left"},
                           AlignBtn{"tk_align_mid_u", "Align UVs or UV shells along U, to the center/middle", "centerU"},
                           AlignBtn{"tk_align_right", "Align UVs or UV shells along U, to the right/maximum", "right"},
                           AlignBtn{"tk_align_top", "Align UVs or UV shells along V, to the top/maximum", "top"},
                           AlignBtn{"tk_align_mid_v", "Align UVs or UV shells along V, to the center/middle", "centerV"},
                           AlignBtn{"tk_align_bottom", "Align UVs or UV shells along V, to the bottom/minimum", "bottom"}}) {
            auto* b = new QToolButton(body);
            b->setIcon(uv_icon(a.kind, 20));
            b->setIconSize(QSize(20, 20));
            b->setFixedSize(24, 22);
            b->setAutoRaise(true);
            b->setToolTip(a.tip);
            const QString to = a.to;
            connect(b, &QToolButton::clicked, this, [this, to] {
                run("texAlignShells", QJsonObject{{"alignTo", to}});
                Host::get()->poke();
            });
            alignBtns->addWidget(b);
        }
        alignBtns->addStretch(1);
        alignRow->addLayout(alignBtns, 1);
        v->addLayout(alignRow);
        auto* linearRow = new QHBoxLayout();
        linearRow->addSpacing(62);
        auto* linear = tool_btn(body, "Linear Align", cmd("texLinearAlignUVs"));
        linear->setFixedWidth(125);
        linearRow->addWidget(linear);
        linearRow->addStretch(1);
        v->addLayout(linearRow);

        auto* snapSub = subarea(body);
        auto* snapRow = new QHBoxLayout(snapSub);
        snapRow->setContentsMargins(4, 5, 4, 5);
        snapRow->setSpacing(2);
        auto* snapLabel = new QLabel("Snap", snapSub);
        snapLabel->setFixedWidth(60);
        snapLabel->setAlignment(Qt::AlignCenter);
        snapLabel->setStyleSheet("QLabel { background: transparent; }");
        snapRow->addWidget(snapLabel);
        auto* snapContent = new QVBoxLayout();
        snapContent->setSpacing(2);
        auto* snapTop = new QHBoxLayout();
        snapTop->setSpacing(8);
        auto opt_int = [](const char* key, int def) {
            const QJsonValue v = ask("optionVar", QJsonObject{{"args", QJsonArray{key}}, {"query", true}});
            if (v.isDouble()) return int(v.toDouble());
            if (v.isBool()) return v.toBool() ? 1 : 0;
            return def;
        };
        auto* posGrid = new QGridLayout();
        posGrid->setSpacing(2);
        static const char* where[] = {"top left", "top", "top right", "left", "middle", "right", "bottom left", "bottom", "bottom right"};
        int snapMinU = opt_int("polyUVsnapMinU", 0);
        int snapMaxU = opt_int("polyUVsnapMaxU", 1);
        int snapMinV = opt_int("polyUVsnapMinV", 0);
        int snapMaxV = opt_int("polyUVsnapMaxV", 1);
        auto* rangeGrid = new QGridLayout();
        rangeGrid->setSpacing(1);
        auto small_spin = [&](int val, const QString& tip, const char* key, const char* name) {
            auto* sp = new QSpinBox(snapSub);
            sp->setObjectName(name);
            sp->setRange(-100, 100);
            sp->setValue(val);
            sp->setFixedSize(24, 20);
            sp->setButtonSymbols(QAbstractSpinBox::NoButtons);
            sp->setStyleSheet("QSpinBox { background: #2b2b2b; color: #d0d0d0; border: none; }");
            sp->setToolTip(tip);
            connect(sp, QOverload<int>::of(&QSpinBox::valueChanged), this, [key](int v) {
                exec_quiet("optionVar", QJsonObject{{"intValue", QJsonArray{key, v}}});
            });
            return sp;
        };
        QSpinBox* uMin = small_spin(snapMinU, "Minimum U", "polyUVsnapMinU", "uvTkSnapMinU");
        QSpinBox* uMax = small_spin(snapMaxU, "Maximum U", "polyUVsnapMaxU", "uvTkSnapMaxU");
        QSpinBox* vMin = small_spin(snapMinV, "Minimum V", "polyUVsnapMinV", "uvTkSnapMinV");
        QSpinBox* vMax = small_spin(snapMaxV, "Maximum V", "polyUVsnapMaxV", "uvTkSnapMaxV");
        auto snap_shell = [this, uMin, uMax, vMin, vMax](int pos) {
            run("texSnapShells", QJsonObject{{"position", pos}, {"uMin", uMin->value()}, {"uMax", uMax->value()},
                                             {"vMin", vMin->value()}, {"vMax", vMax->value()}});
            Host::get()->poke();
        };
        for (int i = 0; i < 9; ++i) {
            auto* b = new QToolButton(snapSub);
            b->setIcon(uv_icon(i == 4 ? "tk_snap_center" : "tk_snap_corner", 20));
            b->setIconSize(QSize(20, 20));
            b->setFixedSize(24, 22);
            b->setAutoRaise(true);
            b->setToolTip(QString("Move the selected UV shells to the %1 of the UV range").arg(where[i]));
            connect(b, &QToolButton::clicked, this, [snap_shell, i] { snap_shell(i); });
            posGrid->addWidget(b, i / 3, i % 3);
        }
        snapTop->addLayout(posGrid);
        rangeGrid->addWidget(new QLabel("U:", snapSub), 0, 0);
        rangeGrid->addWidget(uMin, 0, 1);
        rangeGrid->addWidget(uMax, 0, 2);
        rangeGrid->addWidget(new QLabel("V:", snapSub), 1, 0);
        rangeGrid->addWidget(vMin, 1, 1);
        rangeGrid->addWidget(vMax, 1, 2);
        snapTop->addLayout(rangeGrid);
        snapTop->addStretch(1);
        snapContent->addLayout(snapTop);

        auto* togetherRow = new QHBoxLayout();
        togetherRow->setSpacing(2);
        const int shellDir = opt_int("polySnapShellDirection", 0);
        auto* ab = make_toggle(snapSub, "AB", "Select this option to snap UV shell A to UV shell B", shellDir == 0);
        auto* ba = make_toggle(snapSub, "BA", "Select this option to snap UV shell B to UV shell A", shellDir == 1);
        ab->setProperty("uvSnapShellDir", 0);
        ba->setProperty("uvSnapShellDir", 1);
        auto* togGroup = new QButtonGroup(snapSub);
        togGroup->addButton(ab);
        togGroup->addButton(ba);
        connect(ab, &QToolButton::toggled, this, [](bool on) { if (on) exec_quiet("optionVar", QJsonObject{{"intValue", QJsonArray{"polySnapShellDirection", 0}}}); });
        connect(ba, &QToolButton::toggled, this, [](bool on) { if (on) exec_quiet("optionVar", QJsonObject{{"intValue", QJsonArray{"polySnapShellDirection", 1}}}); });
        auto* together = tool_btn(snapSub, "Snap Together", [this, ba] { snap_together(ba->isChecked()); });
        togetherRow->addWidget(together, 1);
        togetherRow->addWidget(ab);
        togetherRow->addWidget(ba);
        snapContent->addLayout(togetherRow);
        auto* stackBtn = tool_btn(snapSub, "Snap and Stack", cmd("texSnapStackShells"));
        stackBtn->setFixedWidth(133);
        auto* stackRow = new QHBoxLayout();
        stackRow->addWidget(stackBtn);
        stackRow->addStretch(1);
        snapContent->addLayout(stackRow);
        auto* gridBtn = tool_btn(snapSub, "Match Grid", cmd("texMatchGrid", QJsonObject{{"gridU", 16.0}, {"gridV", 16.0}}));
        gridBtn->setFixedWidth(133);
        auto* gridRow = new QHBoxLayout();
        gridRow->addWidget(gridBtn);
        gridRow->addStretch(1);
        snapContent->addLayout(gridRow);
        auto* uvBtn = tool_btn(snapSub, "Match UVs", cmd("texMatchUVs", QJsonObject{{"tolerance", 0.01}}));
        uvBtn->setFixedWidth(133);
        auto* uvRow = new QHBoxLayout();
        uvRow->addWidget(uvBtn);
        uvRow->addStretch(1);
        snapContent->addLayout(uvRow);
        auto* normRow = new QHBoxLayout();
        normRow->setSpacing(2);
        auto* normU = make_toggle(snapSub, "U", "Normalize UVs along U", true);
        auto* normV = make_toggle(snapSub, "V", "Normalize UVs along V", true);
        auto* normBtn = tool_btn(snapSub, "Normalize", [this, normU, normV] {
            if (!normU->isChecked() && !normV->isChecked()) { normU->setChecked(true); normV->setChecked(true); }
            int dir = 0;
            if (normU->isChecked() && !normV->isChecked()) dir = 1;
            if (!normU->isChecked() && normV->isChecked()) dir = 2;
            run("polyNormalizeUV", QJsonObject{{"normalizeType", 1}, {"preserveAspectRatio", true}, {"centerOnTile", true}, {"normalizeDirection", dir}});
            Host::get()->poke();
        });
        connect(normU, &QToolButton::toggled, this, [normU, normV](bool on) { if (!on && !normV->isChecked()) normV->setChecked(true); });
        connect(normV, &QToolButton::toggled, this, [normU, normV](bool on) { if (!on && !normU->isChecked()) normU->setChecked(true); });
        normRow->addWidget(normBtn, 1);
        normRow->addWidget(normU);
        normRow->addWidget(normV);
        snapContent->addLayout(normRow);
        snapRow->addLayout(snapContent, 1);
        v->addWidget(snapSub);
    }

    // Arrange and Layout: the Distribute pad, orient/stack/gather/randomize, Measure and Layout.
    {
        QWidget* body = fold(page, "Arrange and Layout", w, true);
        auto* v = new QVBoxLayout(body);
        v->setContentsMargins(2, 2, 2, 4);
        v->setSpacing(2);
        auto make_toggle = [&](QWidget* parent, const QString& text, const QString& tip, bool checked) {
            auto* b = new QToolButton(parent);
            b->setObjectName("uvTkToggle");
            b->setText(text);
            b->setCheckable(true);
            b->setChecked(checked);
            b->setFixedSize(28, 22);
            b->setToolTip(tip);
            return b;
        };
        auto* distSub = subarea(body);
        auto* drow = new QHBoxLayout(distSub);
        drow->setContentsMargins(4, 5, 4, 5);
        drow->setSpacing(2);
        auto* distLabel = new QLabel("Distribute", distSub);
        distLabel->setFixedWidth(60);
        distLabel->setAlignment(Qt::AlignCenter);
        distLabel->setStyleSheet("QLabel { background: transparent; }");
        drow->addWidget(distLabel);
        auto* factor = number(0.0, 0.0, 10.0, body);
        factor->setDecimals(4);
        factor->setFixedWidth(58);
        factor->setFixedHeight(22);
        factor->setStyleSheet("QDoubleSpinBox { background: #2b2b2b; color: #e4e4e4; border: none; padding: 1px 3px; }");
        factor->setToolTip("Shell padding (units)");
        auto* distGrid = new QGridLayout();
        distGrid->setSpacing(2);
        auto make_nudge = [&](const QString& kind, const QString& tip, const QString& dir) {
            auto* b = new QToolButton(distSub);
            b->setIcon(uv_icon(QString("tk_nudge_%1").arg(kind), 18));
            b->setIconSize(QSize(18, 18));
            b->setFixedSize(24, 22);
            b->setAutoRaise(true);
            b->setToolTip(tip);
            connect(b, &QToolButton::clicked, this, [this, factor, dir] {
                run("texDistributeShells", QJsonObject{{"direction", dir}, {"spacing", factor->value()}});
                Host::get()->poke();
            });
            return b;
        };
        distGrid->addWidget(make_nudge("up", "Distribute upwards along V", "up"), 0, 1, Qt::AlignCenter);
        distGrid->addWidget(make_nudge("left", "Distribute leftwards along U", "left"), 1, 0, Qt::AlignCenter);
        distGrid->addWidget(factor, 1, 1);
        distGrid->addWidget(make_nudge("right", "Distribute rightwards along U", "right"), 1, 2, Qt::AlignCenter);
        distGrid->addWidget(make_nudge("down", "Distribute downwards along V", "down"), 2, 1, Qt::AlignCenter);
        auto* target = new QToolButton(distSub);
        target->setText("Target");
        target->setObjectName("uvTkToolButton");
        target->setFixedSize(64, 22);
        target->setToolTip("Distribute towards target shell");
        connect(target, &QToolButton::clicked, this, cmd("texDistributeShellsToTarget"));
        distGrid->addWidget(target, 1, 3, Qt::AlignCenter);
        drow->addLayout(distGrid, 1);
        v->addWidget(distSub);

        auto* g = new QGridLayout();
        g->setSpacing(2);
        int row = 0, col = 0;
        auto add = [&](const QString& label, std::function<void()> fn) {
            g->addWidget(tool_btn(body, label, std::move(fn)), row, col);
            if (++col == 2) { col = 0; ++row; }
        };
        add("Orient Shells", cmd("texOrientShells"));
        add("Orient to Edges", cmd("texOrientEdge"));
        add("Stack Shells", cmd("texStackShells"));
        add("Unstack Shells", cmd("texUnstackShells"));
        add("Stack and Orient", [this] {
            run("texStackShells");
            run("texOrientShells");
            Host::get()->poke();
        });
        add("Stack Similar", cmd("polyUVStackSimilarShells"));
        add("Gather Shells", cmd("texGatherShells"));
        add("Randomize Shells", cmd("texRandomizeShells", QJsonObject{{"translate", 0.1}, {"rotate", 15.0}, {"scale", 10.0}, {"seed", 1}}));
        v->addLayout(g);

        auto* measureRow = new QHBoxLayout();
        measureRow->setSpacing(2);
        auto* mkind = new QComboBox(body);
        mkind->setObjectName("uvTkMeasureType");
        no_stray_wheel(mkind);
        mkind->addItems({"U Distance", "V Distance", "Pixel Distance", "Angle Between"});
        mkind->setCurrentIndex(2);
        mkind->setToolTip("Measure type between two selected components");
        auto* mout = new QLineEdit(body);
        mout->setObjectName("uvTkMeasureResult");
        mout->setReadOnly(true);
        mout->setText("0");
        mout->setFixedHeight(22);
        mout->setStyleSheet("QLineEdit { background: #2b2b2b; color: #d0d0d0; border: none; padding: 1px 4px; }");
        auto* mbtn = tool_btn(body, "Measure", [this, mkind, mout] {
            QString err;
            const QString out = uv_measure_result(canvas_, mkind->currentIndex(), &err);
            if (!err.isEmpty()) {
                log(QString("// Warning: Measure: %1 //").arg(err), 4);
                return;
            }
            mout->setText(out);
            mout->setCursorPosition(0);
        });
        mbtn->setObjectName("uvTkMeasureBtn");
        mbtn->setFixedWidth(133);
        measureRow->addWidget(mbtn);
        measureRow->addWidget(mkind, 1);
        v->addLayout(measureRow);
        v->addWidget(mout);

        auto* uBtn = make_toggle(body, "U", "Pack UV shells along the U axis", true);
        auto* vBtn = make_toggle(body, "V", "Pack UV shells along the V axis", false);
        auto* layoutGroup = new QButtonGroup(body);
        layoutGroup->addButton(uBtn);
        layoutGroup->addButton(vBtn);
        auto* layoutBtn = tool_btn(body, "Layout", cmd("u3dLayout"));
        layoutBtn->setFixedWidth(133);
        auto* layoutRow = new QHBoxLayout();
        layoutRow->addWidget(layoutBtn);
        layoutRow->addStretch(1);
        v->addLayout(layoutRow);
        auto* alongBtn = tool_btn(body, "Layout Along", [this, uBtn] {
            run("texLayoutAlong", QJsonObject{{"direction", uBtn->isChecked() ? "u" : "v"}});
            Host::get()->poke();
        });
        alongBtn->setFixedWidth(133);
        auto* alongRow = new QHBoxLayout();
        alongRow->setSpacing(2);
        alongRow->addWidget(alongBtn);
        alongRow->addStretch(1);
        alongRow->addWidget(uBtn);
        alongRow->addWidget(vBtn);
        v->addLayout(alongRow);
    }

    // UV Sets, a resizable pane pinned at the bottom of the UV Toolkit. Its vertical splitter resizes and
    // collapses it; the title stays visible while collapsed, with no inner collapse toggle.
    auto* uvSetsBox = new UvSetsPane(panel);
    uvSetsBox->setObjectName("uvTkUVSetsPane");
    uvSetsBox->setSizePolicy(QSizePolicy::Preferred, QSizePolicy::Expanding);
    QSplitter* tkSplit = nullptr;
    {
        QWidget* body = uvSetsBox->body();
        auto* uvSetsLayout = new QVBoxLayout(body);
        uvSetsLayout->setContentsMargins(0, 0, 0, 0);
        uvSetsLayout->setSpacing(0);
        auto* v = new QVBoxLayout();
        uvSetsLayout->addLayout(v);
        v->setContentsMargins(4, 4, 4, 4);
        v->setSpacing(4);
        auto make_tk_button = [&](const QString& kind, const QString& tip, const QString& name) {
            auto* b = new QToolButton(body);
            b->setObjectName(name);
            b->setIcon(uv_icon(kind, 22));
            b->setIconSize(QSize(22, 22));
            b->setFixedSize(24, 24);
            b->setAutoRaise(true);
            b->setToolTip(tip);
            return b;
        };
        auto* top = new QHBoxLayout();
        top->setSpacing(2);
        top->addStretch(1);
        QToolButton* createBtn = make_tk_button("uvset_create", "Create empty UV set\nShift + LMB: Options", "uvTkUVSetCreateBtn");
        QToolButton* copyBtn = make_tk_button("uvset_copy", "Copy the selected face's UVs from the active UVset to the specified UVset", "uvTkUVSetCopyToBtn");
        QToolButton* dupBtn = make_tk_button("uvset_duplicate", "Duplicate UV Set", "uvTkUVSetDuplicateBtn");
        QToolButton* propBtn = make_tk_button("uvset_propagate", "Propagate UV Set: Copy current UV set to all selected meshes that do not contain this UV set", "uvTkUVSetPropagateBtn");
        top->addWidget(createBtn);
        top->addWidget(copyBtn);
        top->addWidget(dupBtn);
        top->addWidget(propBtn);
        v->addLayout(top);

        auto* lists = new QHBoxLayout();
        lists->setSpacing(0);
        auto* leftCol = new QVBoxLayout();
        leftCol->setSpacing(0);
        auto* objHeader = new QLabel("Object", body);
        objHeader->setAlignment(Qt::AlignCenter);
        objHeader->setFixedHeight(22);
        objHeader->setStyleSheet("QLabel { background: #5d5d5d; color: #e0e0e0; }");
        leftCol->addWidget(objHeader);
        auto* objList = new QListWidget(body);
        objList->setObjectName("uvTkObjectList");
        objList->setSelectionMode(QAbstractItemView::ExtendedSelection);
        objList->setEditTriggers(QAbstractItemView::NoEditTriggers);
        objList->setMinimumHeight(80);
        objList->setStyleSheet("QListWidget { background: #2b2b2b; color: #cfcfcf; border: none; outline: none; }"
                               "QListWidget::item { padding: 4px 6px; }"
                               "QListWidget::item:selected { background: #5285a6; color: #e6e6e6; }");
        leftCol->addWidget(objList);
        lists->addLayout(leftCol, 1);
        lists->addWidget(new UvSetHandle(body));
        auto* rightCol = new QVBoxLayout();
        rightCol->setSpacing(0);
        auto* setHeader = new QLabel("UV Set", body);
        setHeader->setObjectName("uvTkUVSetHeader");
        setHeader->setAlignment(Qt::AlignCenter);
        setHeader->setFixedHeight(22);
        setHeader->setStyleSheet("QLabel { background: #5d5d5d; color: #e0e0e0; }");
        rightCol->addWidget(setHeader);
        auto* setList = new QListWidget(body);
        setList->setObjectName("uvTkUVSetList");
        setList->setSelectionMode(QAbstractItemView::ExtendedSelection);
        setList->setEditTriggers(QAbstractItemView::DoubleClicked | QAbstractItemView::EditKeyPressed);
        setList->setMinimumHeight(80);
        setList->setStyleSheet("QListWidget { background: #2b2b2b; color: #cfcfcf; border: none; outline: none; }"
                               "QListWidget::item { padding: 4px 6px; }"
                               "QListWidget::item:selected { background: #5285a6; color: #e6e6e6; }"
                               "QLineEdit { background: #3a3a3a; color: #e0e0e0; border: 1px solid #555; }");
        rightCol->addWidget(setList);
        lists->addLayout(rightCol, 1);
        v->addLayout(lists);

        auto* bottom = new QHBoxLayout();
        bottom->setSpacing(2);
        QToolButton* shareBtn = make_tk_button("uvset_share", "Share Instances: Select the polygon to be shared followed by the instance to share", "uvTkUVSetShaInsBtn");
        QToolButton* selShareBtn = make_tk_button("uvset_select_shared", "Select Shared Instances: Select instances that share the UV set family with the selected instance", "uvTkUVSetSelShaInsBtn");
        QToolButton* linkBtn = make_tk_button("uvset_link", "Open Relationship Editor in UV-Centric UV Linking mode\nRMB:Open Relationship Editor in Texture-Centric UV Linking mode", "uvTkUVSetLinkEditorBtn");
        QToolButton* autoBtn = make_tk_button("uvset_autoload", "Auto-Load Textures: Automatically load linked textures for selected UV sets", "uvTkUVSetAutoLoadBtn");
        autoBtn->setCheckable(true);
        autoBtn->setStyleSheet("QToolButton:checked { background: #5285a6; }");
        autoBtn->setChecked(ask("optionVar", QJsonObject{{"args", QJsonArray{"textureWindowAutoLoadTextures"}}, {"query", true}}).toInt() != 0);
        QToolButton* snapBtn = make_tk_button("snapshot", "UV Snapshot: Save an image file of the current UV layout to then use as a background reference layer for texture work in an image editor", "uvTkUVSetSnapshotBtn");
        shareBtn->setEnabled(false);
        shareBtn->setToolTip("Not implemented yet");
        selShareBtn->setEnabled(false);
        selShareBtn->setToolTip("Not implemented yet");
        linkBtn->setEnabled(false);
        linkBtn->setToolTip("Not implemented yet");
        bottom->addWidget(shareBtn);
        bottom->addWidget(selShareBtn);
        bottom->addStretch(1);
        bottom->addWidget(linkBtn);
        bottom->addWidget(autoBtn);
        bottom->addWidget(snapBtn);
        v->addLayout(bottom);

        auto selected_objects = [objList] {
            QStringList out;
            for (QListWidgetItem* it : objList->selectedItems()) out << it->data(Qt::UserRole).toString();
            if (out.isEmpty() && objList->count() > 0) out << objList->item(0)->data(Qt::UserRole).toString();
            return out;
        };
        auto selected_sets = [setList] {
            QStringList out;
            for (QListWidgetItem* it : setList->selectedItems()) out << it->text();
            return out;
        };
        auto current_set = [setList] {
            const QList<QListWidgetItem*> sel = setList->selectedItems();
            return sel.isEmpty() ? QString() : sel.first()->text();
        };
        auto set_busy = [objList, setList](bool busy) {
            objList->setProperty("uvBusy", busy);
            setList->setProperty("uvBusy", busy);
        };
        auto schedule_refresh = [this] { QTimer::singleShot(0, this, [this] { refresh_uv_sets_list(); }); };
        auto do_snapshot = [this] {
            QJsonArray m;
            for (const QString& path : canvas_->mesh_paths()) m.append(path);
            if (m.isEmpty()) return;
            const QString f = QFileDialog::getSaveFileName(this, "UV Snapshot", "uv_snapshot.png", "PNG (*.png)");
            if (f.isEmpty()) return;
            exec("select", QJsonObject{{"args", m}});
            exec("uvSnapshot", QJsonObject{{"name", f}, {"xResolution", 2048}, {"yResolution", 2048}});
        };
        auto copy_to_set = [this](const QStringList& objs, const QString& cur, const QString& to) {
            if (cur.isEmpty() || to.isEmpty() || cur == to) return;
            for (const QString& obj : objs) {
                exec("polyCopyUV", QJsonObject{{"args", QJsonArray{obj}}, {"uvSetNameInput", cur}, {"uvSetName", to}});
            }
            Host::get()->poke();
        };
        auto copy_to_new = [this](const QStringList& objs, const QString& cur) {
            for (const QString& obj : objs) {
                if (!cur.isEmpty()) exec("polyUVSet", QJsonObject{{"args", QJsonArray{obj}}, {"copy", true}, {"uvSet", cur}});
            }
            Host::get()->poke();
        };
        auto fill_copy_menu = [&](UvMenu* menu, const QStringList& objs, const QString& cur) {
            const QString target = objs.isEmpty() ? QString() : objs.first();
            QStringList names;
            if (!target.isEmpty())
                for (const QJsonValue& v : ask("polyUVSet", QJsonObject{{"args", QJsonArray{target}}, {"query", true}, {"queried", QJsonArray{"allUVSets"}}}).toArray()) names << v.toString();
            if (names.isEmpty()) {
                QAction* none = menu->addAction("No object selected.");
                none->setEnabled(false);
            }
            for (const QString& n : names) {
                QAction* a = menu->addAction(n);
                a->setEnabled(n != cur);
                a->setToolTip("Copy the selected face's UVs from the active UVset to the specified UVset");
                connect(a, &QAction::triggered, this, [copy_to_set, objs, cur, n] { copy_to_set(objs, cur, n); });
            }
            menu->addSeparator();
            QAction* newSet = menu->addAction("Copy into New UV Set");
            newSet->setProperty("optionBox", true);
            newSet->setToolTip("Copy the selected face's UVs from the active UVset to a new UVset");
            connect(newSet, &QAction::triggered, this, [copy_to_new, objs, cur] { copy_to_new(objs, cur); });
        };
        auto show_copy_menu = [this, body, fill_copy_menu, selected_objects, current_set](QToolButton* btn) {
            const QStringList objs = selected_objects();
            auto* menu = new UvMenu(body);
            menu->setAttribute(Qt::WA_DeleteOnClose);
            fill_copy_menu(menu, objs, current_set());
            menu->popup(btn->mapToGlobal(QPoint(0, btn->height())));
        };

        connect(createBtn, &QToolButton::clicked, this, [this, selected_objects] {
            const QStringList objs = selected_objects();
            for (const QString& obj : objs)
                exec("polyUVSet", QJsonObject{{"args", QJsonArray{obj}}, {"create", true}});
            Host::get()->poke();
        });
        connect(copyBtn, &QToolButton::clicked, this, [show_copy_menu, copyBtn] { show_copy_menu(copyBtn); });
        copyBtn->setContextMenuPolicy(Qt::CustomContextMenu);
        connect(copyBtn, &QToolButton::customContextMenuRequested, this, [show_copy_menu, copyBtn] { show_copy_menu(copyBtn); });
        connect(dupBtn, &QToolButton::clicked, this, [this, selected_objects, selected_sets] {
            const QStringList objs = selected_objects();
            const QStringList sets = selected_sets();
            for (const QString& obj : objs)
                for (const QString& set : sets)
                    exec("polyUVSet", QJsonObject{{"args", QJsonArray{obj}}, {"copy", true}, {"uvSet", set}});
            Host::get()->poke();
        });
        connect(propBtn, &QToolButton::clicked, this, [this, objList, setList, selected_objects] {
            const QStringList objs = selected_objects();
            QStringList sets;
            for (QListWidgetItem* it : setList->selectedItems()) sets << it->text();
            if (sets.isEmpty() && !objs.isEmpty()) {
                const QJsonArray c = ask("polyUVSet", QJsonObject{{"args", QJsonArray{objs.first()}}, {"query", true}, {"queried", QJsonArray{"currentUVSet"}}}).toArray();
                if (!c.isEmpty()) sets << c.first().toString();
            }
            QStringList allObjs;
            for (int i = 0; i < objList->count(); ++i) allObjs << objList->item(i)->data(Qt::UserRole).toString();
            for (const QString& set : sets) {
                QString source;
                for (const QString& obj : objs.isEmpty() ? allObjs : objs) {
                    const QJsonArray have = ask("polyUVSet", QJsonObject{{"args", QJsonArray{obj}}, {"query", true}, {"queried", QJsonArray{"allUVSets"}}}).toArray();
                    for (const QJsonValue& v : have)
                        if (v.toString() == set) { source = obj; break; }
                    if (!source.isEmpty()) break;
                }
                if (source.isEmpty()) {
                    for (const QString& obj : allObjs) {
                        const QJsonArray have = ask("polyUVSet", QJsonObject{{"args", QJsonArray{obj}}, {"query", true}, {"queried", QJsonArray{"allUVSets"}}}).toArray();
                        for (const QJsonValue& v : have)
                            if (v.toString() == set) { source = obj; break; }
                        if (!source.isEmpty()) break;
                    }
                }
                if (source.isEmpty()) continue;
                QJsonArray targets;
                for (const QString& obj : allObjs) targets.append(obj);
                exec("texPropagateUVSet", QJsonObject{{"args", targets}, {"uvSet", set}, {"source", source}});
            }
            Host::get()->poke();
        });
        connect(snapBtn, &QToolButton::clicked, this, do_snapshot);
        connect(autoBtn, &QToolButton::toggled, this, [](bool on) {
            set_auto_load_textures(on);
            Host::get()->poke();
        });
        connect(objList, &QListWidget::itemSelectionChanged, this, [schedule_refresh] { schedule_refresh(); });
        connect(setList, &QListWidget::itemSelectionChanged, this, [this, objList, setList, set_busy, schedule_refresh] {
            if (setList->signalsBlocked()) return;
            const QList<QListWidgetItem*> sel = setList->selectedItems();
            if (sel.size() != 1) return;
            const QString set = sel.first()->text();
            QStringList targets;
            for (QListWidgetItem* it : objList->selectedItems()) targets << it->data(Qt::UserRole).toString();
            set_busy(true);
            for (const QString& obj : targets)
                exec("polyUVSet", QJsonObject{{"args", QJsonArray{obj}}, {"currentUVSet", true}, {"uvSet", set}});
            Host::get()->poke();
            set_busy(false);
            schedule_refresh();
        });
        connect(setList, &QListWidget::itemChanged, this, [this, objList, setList, set_busy, schedule_refresh](QListWidgetItem* item) {
            if (setList->signalsBlocked() || !item) return;
            const QString oldName = item->data(Qt::UserRole).toString();
            const QString newName = item->text().trimmed();
            if (newName.isEmpty() || newName == oldName) {
                const QSignalBlocker hold(setList);
                item->setText(oldName);
                return;
            }
            QStringList targets;
            for (QListWidgetItem* it : objList->selectedItems()) targets << it->data(Qt::UserRole).toString();
            {
                const QSignalBlocker hold(setList);
                item->setData(Qt::UserRole, newName);
            }
            set_busy(true);
            for (const QString& obj : targets)
                exec("polyUVSet", QJsonObject{{"args", QJsonArray{obj}}, {"rename", true}, {"uvSet", oldName}, {"newUVSet", newName}});
            Host::get()->poke();
            set_busy(false);
            schedule_refresh();
        });
        setList->setContextMenuPolicy(Qt::CustomContextMenu);
        connect(setList, &QListWidget::customContextMenuRequested, this, [this, setList, selected_objects, selected_sets, current_set, fill_copy_menu, do_snapshot](QPoint pos) {
            const QListWidgetItem* hit = setList->itemAt(pos);
            auto* menu = new UvMenu(setList);
            menu->setAttribute(Qt::WA_DeleteOnClose);
            if (!hit) {
                QAction* create = menu->addAction("Create empty UV set");
                connect(create, &QAction::triggered, this, [this, selected_objects] {
                    const QStringList objs = selected_objects();
                    for (const QString& obj : objs) exec("polyUVSet", QJsonObject{{"args", QJsonArray{obj}}, {"create", true}});
                    Host::get()->poke();
                });
                menu->popup(setList->mapToGlobal(pos));
                return;
            }
            const QStringList objs = selected_objects();
            const int row = setList->row(const_cast<QListWidgetItem*>(hit));
            const QString clickedSet = hit->text();
            const bool clickedIsSelected = hit->isSelected();
            QStringList sets = selected_sets();
            if (!clickedIsSelected || sets.isEmpty()) sets = QStringList{clickedSet};
            // The first row is the default UV set: it stays undeletable whether picked alone or with other rows.
            bool touchesDefault = row == 0;
            for (QListWidgetItem* it : setList->selectedItems())
                if (setList->row(it) == 0) touchesDefault = true;
            auto unavailable = [menu](const QString& label) {
                QAction* a = menu->addAction(label);
                a->setEnabled(false);
                a->setToolTip("Not implemented yet");
                return a;
            };
            unavailable("Move to Top");
            unavailable("Move Up");
            unavailable("Move Down");
            menu->addSeparator();
            UvMenu* copy = uv_sub_menu(menu, "Copy UVs to UV Set");
            fill_copy_menu(copy, objs, clickedSet);
            QAction* dup = menu->addAction("Duplicate");
            connect(dup, &QAction::triggered, this, [this, objs, sets] {
                for (const QString& obj : objs)
                    for (const QString& set : sets)
                        exec("polyUVSet", QJsonObject{{"args", QJsonArray{obj}}, {"copy", true}, {"uvSet", set}});
                Host::get()->poke();
            });
            QAction* del = menu->addAction("Delete");
            const bool canDelete = !touchesDefault && !sets.isEmpty();
            del->setEnabled(canDelete);
            if (!canDelete) del->setToolTip("The default UV set cannot be deleted");
            del->setStatusTip(canDelete ? QString() : QStringLiteral("The default UV set cannot be deleted"));
            connect(del, &QAction::triggered, this, [this, objs, sets] {
                for (const QString& obj : objs)
                    for (const QString& set : sets)
                        exec("polyUVSet", QJsonObject{{"args", QJsonArray{obj}}, {"delete", true}, {"uvSet", set}});
                Host::get()->poke();
            });
            menu->addSeparator();
            QAction* snap = menu->addAction("Snapshot...");
            connect(snap, &QAction::triggered, this, do_snapshot);
            menu->popup(setList->mapToGlobal(pos));
        });
        connect(setList, &QListWidget::itemDoubleClicked, this, [setList](QListWidgetItem* it) {
            if (it) setList->editItem(it);
        });
    }

    page->addStretch(1);
    scroll->setWidget(w);
    // The scrolling frames and the UV Sets pane are a vertical splitter; dragging its handle resizes the UV Sets
    // pane and dragging it to the bottom collapses the pane, as the reference's pane separator does.
    tkSplit = new QSplitter(Qt::Vertical, panel);
    tkSplit->setObjectName("uvTkSplitter");
    tkSplit->setChildrenCollapsible(true);
    tkSplit->setHandleWidth(5);
    tkSplit->setStyleSheet("QSplitter::handle { background: #333333; border-top: 1px solid #2b2b2b; border-bottom: 1px solid #2b2b2b; }"
                           "QSplitter::handle:hover { background: #5285a6; }");
    tkSplit->addWidget(scroll);
    tkSplit->addWidget(uvSetsBox);
    tkSplit->setStretchFactor(0, 1);
    tkSplit->setStretchFactor(1, 0);
    tkSplit->setCollapsible(0, false);
    tkSplit->setCollapsible(1, false);
    tkSplit->setSizes({500, 330});
    outer->addWidget(tkSplit, 1);
    QTimer::singleShot(0, this, [tkSplit] {
        if (!tkSplit) return;
        const int total = tkSplit->height();
        if (total > 200) {
            const int want = qBound(140, 330, total - 160);
            tkSplit->setSizes({total - want, want});
        }
    });
    return panel;
}


void UvEditor::sync_pin_controls() {
    bool hasSel = false, anySelPin = false, allSelPin = false, anyPin = false;
    canvas_->pin_stats(hasSel, anySelPin, allSelPin, anyPin);
    const bool hasMeshes = !canvas_->mesh_paths().isEmpty();
    auto apply = [&](const QString& role, bool enabled, bool checked) {
        for (QAction* a : findChildren<QAction*>()) {
            if (a->property("uvPinRole").toString() != role) continue;
            QSignalBlocker hold(a);
            a->setEnabled(enabled);
            if (a->isCheckable()) a->setChecked(checked);
        }
        for (QToolButton* b : findChildren<QToolButton*>()) {
            if (b->property("uvPinRole").toString() != role) continue;
            QSignalBlocker hold(b);
            b->setEnabled(enabled);
            if (b->isCheckable()) b->setChecked(checked);
        }
    };
    apply("pin", hasSel && !allSelPin, hasSel && allSelPin);
    apply("invert", hasSel, hasSel && anySelPin && !allSelPin);
    apply("unpin", hasSel && anySelPin, hasSel && !anySelPin);
    apply("unpinAll", anyPin, hasMeshes && !anyPin);
    apply("pinTool", hasMeshes, canvas_->tool() == "brush:pin");
}

void UvEditor::sync_toolkit_controls() {
    auto spin_value = [](QDoubleSpinBox* sp, double v) {
        if (!sp) return;
        if (std::abs(sp->value() - v) < 1e-9) return;
        QSignalBlocker hold(sp);
        sp->setValue(v);
    };
    auto int_spin = [](QSpinBox* sp, int v) {
        if (!sp || sp->value() == v) return;
        QSignalBlocker hold(sp);
        sp->setValue(v);
    };
    auto opt_int = [](const char* key, int def) {
        const QJsonValue v = ask("optionVar", QJsonObject{{"args", QJsonArray{QString(key)}}, {"query", true}});
        return v.isDouble() ? int(v.toDouble()) : v.isBool() ? (v.toBool() ? 1 : 0) : def;
    };
    const QPointF center = canvas_->display_center();
    spin_value(findChild<QDoubleSpinBox*>("uvTkMoveU"), center.x());
    spin_value(findChild<QDoubleSpinBox*>("uvTkMoveV"), center.y());
    spin_value(findChild<QDoubleSpinBox*>("uvTkMoveFactor"), uv_float_opt("polyNudgeUVFactor", 0.10));
    spin_value(findChild<QDoubleSpinBox*>("uvTkRotateValue"), uv_float_opt("polyRotateUVAngle", 90.0));
    spin_value(findChild<QDoubleSpinBox*>("uvTkScaleFactor"), uv_float_opt("polyScaleUVFactor", 2.0));
    if (auto* edit = findChild<QPushButton*>("uvTkEditPivot")) {
        if (edit->isChecked() != canvas_->editing_pivot) {
            QSignalBlocker hold(edit);
            edit->setChecked(canvas_->editing_pivot);
        }
    }
    for (int i = 0; i < 9; ++i) {
        if (auto* r = findChild<QRadioButton*>(QString("uvTkPivot%1").arg(i))) {
            const bool on = canvas_->pivot_preset() == i;
            if (r->isChecked() != on) { QSignalBlocker hold(r); r->setChecked(on); }
        }
    }
    if (auto* sel = findChild<QRadioButton*>("uvTkPivotOnSelection"))
        if (sel->isChecked() == canvas_->pivot_use_uv_area()) { QSignalBlocker hold(sel); sel->setChecked(!canvas_->pivot_use_uv_area()); }
    if (auto* area = findChild<QRadioButton*>("uvTkPivotOnArea"))
        if (area->isChecked() != canvas_->pivot_use_uv_area()) { QSignalBlocker hold(area); area->setChecked(canvas_->pivot_use_uv_area()); }
    const QRectF a = canvas_->pivot_area();
    const int vals[4] = {int(std::lround(a.left())), int(std::lround(a.right())), int(std::lround(a.bottom())), int(std::lround(a.top()))};
    const char* names[4] = {"uvTkPivotAreaU0", "uvTkPivotAreaU1", "uvTkPivotAreaV0", "uvTkPivotAreaV1"};
    for (int i = 0; i < 4; ++i) {
        if (auto* sp = findChild<QSpinBox*>(names[i])) {
            sp->setEnabled(canvas_->pivot_use_uv_area());
            if (sp->value() != vals[i]) { QSignalBlocker hold(sp); sp->setValue(vals[i]); }
        }
    }
    if (dim_slider_) {
        const int val = qRound(canvas_->image_opacity * 100.0);
        if (dim_slider_->value() != val) { QSignalBlocker hold(dim_slider_); dim_slider_->setValue(val); }
    }
    spin_value(exposure_field_, canvas_->image_exposure);
    spin_value(gamma_field_, canvas_->image_gamma);
    if (auto* autoBtn = findChild<QToolButton*>("uvTkUVSetAutoLoadBtn")) {
        const bool on = ask("optionVar", QJsonObject{{"args", QJsonArray{"textureWindowAutoLoadTextures"}}, {"query", true}}).toInt() != 0;
        if (autoBtn->isChecked() != on) { QSignalBlocker hold(autoBtn); autoBtn->setChecked(on); }
    }
    if (auto* moveBody = findChild<QWidget*>("uvTkMoveBody")) {
        if (auto* retain = findChild<QCheckBox*>("uvTkRetainSpacing")) {
            const bool on = uv_ctx_bool("texMoveContext", "snapComponentsRelative", true);
            if (retain->isChecked() != on) { QSignalBlocker hold(retain); retain->setChecked(on); }
        }
        const bool snapOn = uv_ctx_bool("texMoveContext", "snap", false);
        const double snapVal = uv_ctx_float("texMoveContext", "snapValue", 0.10);
        moveBody->setProperty("moveSnapOn", snapOn);
        moveBody->setProperty("moveStep", snapVal > 0 ? snapVal : 0.10);
        if (auto* mode = findChild<QLineEdit*>("uvTkMoveSnapMode")) {
            const QString text = snapOn ? "On" : "Off";
            if (mode->text() != text) { QSignalBlocker hold(mode); mode->setText(text); }
        }
        if (auto* stepSpin = findChild<QDoubleSpinBox*>("uvTkMoveStep")) {
            stepSpin->setEnabled(snapOn);
            spin_value(stepSpin, snapVal > 0 ? snapVal : 0.10);
        }
    }
    // Rotate and Scale Step Snap state from their contexts.
    auto sync_snap = [this, &spin_value](const char* ctx, const char* modeName, const char* stepName, double fallback) {
        const bool on = uv_ctx_bool(ctx, "snap", false);
        const double val = uv_ctx_float(ctx, "snapValue", fallback);
        if (auto* mode = findChild<QLineEdit*>(modeName)) {
            const QString text = on ? "On" : "Off";
            if (mode->text() != text) { QSignalBlocker hold(mode); mode->setText(text); }
        }
        if (auto* step = findChild<QDoubleSpinBox*>(stepName)) {
            step->setEnabled(on);
            spin_value(step, val > 0 ? val : fallback);
        }
    };
    sync_snap("texRotateContext", "uvTkRotateSnapMode", "uvTkRotateStep", 15.0);
    sync_snap("texScaleContext", "uvTkScaleSnapMode", "uvTkScaleStep", 1.0);
    if (auto* chk = findChild<QCheckBox*>("uvTkPreventNegativeScale")) {
        const bool on = uv_ctx_bool("texScaleContext", "preventNegativeScale", true);
        if (chk->isChecked() != on) { QSignalBlocker hold(chk); chk->setChecked(on); }
    }
    // Align and Snap ranges and shell direction.
    int_spin(findChild<QSpinBox*>("uvTkSnapMinU"), opt_int("polyUVsnapMinU", 0));
    int_spin(findChild<QSpinBox*>("uvTkSnapMaxU"), opt_int("polyUVsnapMaxU", 1));
    int_spin(findChild<QSpinBox*>("uvTkSnapMinV"), opt_int("polyUVsnapMinV", 0));
    int_spin(findChild<QSpinBox*>("uvTkSnapMaxV"), opt_int("polyUVsnapMaxV", 1));
    const int shellDir = opt_int("polySnapShellDirection", 0);
    for (QToolButton* b : findChildren<QToolButton*>()) {
        if (b->property("uvSnapShellDir").isValid()) {
            const bool on = b->property("uvSnapShellDir").toInt() == shellDir;
            if (b->isChecked() != on) { QSignalBlocker hold(b); b->setChecked(on); }
        }
        if (b->property("uvStitch").isValid()) {
            const bool on = b->property("uvStitch").toInt() == opt_int("uvTkStitchType", 0);
            if (b->isChecked() != on) { QSignalBlocker hold(b); b->setChecked(on); }
        }
    }
    // Soft Selection: the checkbox, falloff mode and curve follow the shared settings, and the radius follows the UV
    // radius so B-drag or another panel's edits update the toolkit immediately.
    if (auto* chk = findChild<QCheckBox*>("uvTkSoftSelect")) {
        const bool on = ask("softSelect", QJsonObject{{"query", true}, {"queried", QJsonArray{"softSelectEnabled"}}}).toInt() != 0;
        if (chk->isChecked() != on) { QSignalBlocker hold(chk); chk->setChecked(on); }
        auto* mode = findChild<QComboBox*>("uvTkSoftFalloffMode");
        auto* radius = findChild<QDoubleSpinBox*>("uvTkSoftRadius");
        auto* curve = findChild<QWidget*>("uvTkSoftCurve");
        auto* reset = findChild<QPushButton*>("uvTkSoftResetCurve");
        if (mode) {
            const int current = std::clamp(ask("softSelect", QJsonObject{{"query", true}, {"queried", QJsonArray{"softSelectFalloff"}}}).toInt(), 0, 3);
            if (mode->currentIndex() != current) { QSignalBlocker hold(mode); mode->setCurrentIndex(current); }
            mode->setEnabled(on);
        }
        if (radius) {
            const double r = ask("softSelect", QJsonObject{{"query", true}, {"queried", QJsonArray{"softSelectUVDistance"}}}).toDouble(0.5);
            if (std::abs(radius->value() - r) > 1e-9) { QSignalBlocker hold(radius); radius->setValue(r); }
            radius->setEnabled(on);
        }
        if (curve) curve->setEnabled(on);
        if (reset) reset->setEnabled(on);
        if (soft_curve_reload_) soft_curve_reload_();
    }
    sync_pin_controls();
}

void UvEditor::begin_step_snap_hold() {
    if (step_snap_held_) return;
    // J is hold-to-snap: remember the Move/Rotate/Scale states, hold Step Snap on in every context (UV and viewport
    // manipulators, as the reference's MoveRotateScaleToolToggleSnapMode touches), and update the toolkit live.
    auto read_snap = [](const QString& command, const QString& name) {
        const QJsonValue v = ask(command, QJsonObject{{"args", QJsonArray{name}}, {"query", true}, {"queried", QJsonArray{"snap"}}});
        return v.isBool() ? v.toBool() : (v.isDouble() && v.toDouble() != 0.0);
    };
    auto write_snap = [](const QString& command, const QString& name, bool on) {
        if (command == name) uv_set_ctx(name, QJsonObject{{"snap", on}});
        else exec(command, QJsonObject{{"args", QJsonArray{name}}, {"edit", true}, {"snap", on}});
    };
    step_snap_held_ = true;
    tex_move_snap_before_ = read_snap("texMoveContext", "texMoveContext");
    tex_rotate_snap_before_ = read_snap("texRotateContext", "texRotateContext");
    tex_scale_snap_before_ = read_snap("texScaleContext", "texScaleContext");
    move_snap_before_ = read_snap("manipMoveContext", "Move");
    rotate_snap_before_ = read_snap("manipRotateContext", "Rotate");
    scale_snap_before_ = read_snap("manipScaleContext", "Scale");
    for (const char* ctx : {"texMoveContext", "texRotateContext", "texScaleContext"}) {
        const QString name = QString::fromLatin1(ctx);
        write_snap(name, name, true);
    }
    for (auto [name, command] : {std::pair{"Move", "manipMoveContext"}, {"Rotate", "manipRotateContext"}, {"Scale", "manipScaleContext"}}) {
        const QString n = QString::fromLatin1(name), c = QString::fromLatin1(command);
        write_snap(c, n, true);
    }
    sync_toolkit_controls();
    Host::get()->poke();
}

void UvEditor::end_step_snap_hold() {
    if (!step_snap_held_) return;
    step_snap_held_ = false;
    // Releasing J puts each context back the way it was before the hold.
    auto write_snap = [](const QString& command, const QString& name, bool on) {
        if (command == name) uv_set_ctx(name, QJsonObject{{"snap", on}});
        else exec(command, QJsonObject{{"args", QJsonArray{name}}, {"edit", true}, {"snap", on}});
    };
    write_snap("texMoveContext", "texMoveContext", tex_move_snap_before_);
    write_snap("texRotateContext", "texRotateContext", tex_rotate_snap_before_);
    write_snap("texScaleContext", "texScaleContext", tex_scale_snap_before_);
    write_snap("manipMoveContext", "Move", move_snap_before_);
    write_snap("manipRotateContext", "Rotate", rotate_snap_before_);
    write_snap("manipScaleContext", "Scale", scale_snap_before_);
    sync_toolkit_controls();
    Host::get()->poke();
}

void UvEditor::reset_ui() {
    canvas_->shaded = false;
    canvas_->show_distortion = false;
    canvas_->show_shell_borders = false;
    canvas_->show_texture_borders = true;
    canvas_->show_grid = true;
    canvas_->show_image = true;
    canvas_->show_checker = false;
    exec_quiet("uiPref", QJsonObject{{"args", QJsonArray{"uvChecker", false}}});
    canvas_->show_uv_stats = true;
    canvas_->show_uv_position = true;
    canvas_->dim_image = false;
    canvas_->image_unfiltered = false;
    canvas_->image_ratio = false;
    canvas_->pixel_snap = false;
    canvas_->image_channels = 0;
    canvas_->image_lo = 0.0;
    canvas_->image_hi = 1.0;
    canvas_->image_exposure = 0.0;
    canvas_->image_gamma = 1.0;
    canvas_->image_opacity = 1.0;
    // The loaded texture and its repeat/offset are left alone (the next refresh reloads the same material texture).
    set_auto_load_textures(false);
    // Transform optionVars, contexts, Align and Snap ranges, and Stitch Together direction to factory defaults.
    for (auto [name, value] : {std::pair{"polyNudgeUVFactor", 0.10}, std::pair{"polyRotateUVAngle", 90.0}, std::pair{"polyScaleUVFactor", 2.0}}) {
        exec_quiet("optionVar", QJsonObject{{"init", true}, {"category", "UV Editor.Transform"}, {"floatValue", QJsonArray{QString(name), value}}});
    }
    for (auto [name, value] : {std::pair{"polyUVsnapMinU", 0}, std::pair{"polyUVsnapMaxU", 1}, std::pair{"polyUVsnapMinV", 0},
                               std::pair{"polyUVsnapMaxV", 1}, std::pair{"polySnapShellDirection", 0}, std::pair{"uvTkStitchType", 0},
                               std::pair{"uvTkNormalizeDirection", 0}, std::pair{"uvTkPivotMode", 0}, std::pair{"polyScaleDirection", 0},
                               std::pair{"polyUVFlipDirection", 1}}) {
        exec_quiet("optionVar", QJsonObject{{"init", true}, {"category", "UV Editor.Align and Snap"}, {"intValue", QJsonArray{QString(name), value}}});
    }
    uv_set_ctx("texMoveContext", QJsonObject{{"snap", false}, {"snapValue", 0.10}, {"snapComponentsRelative", true}});
    uv_set_ctx("texRotateContext", QJsonObject{{"snap", false}, {"snapValue", 15.0}});
    uv_set_ctx("texScaleContext", QJsonObject{{"snap", false}, {"snapValue", 1.0}, {"preventNegativeScale", true}});
    // Toolkit folds: Selection open, everything else collapsed, scrolled to the top.
    for (QToolButton* b : findChildren<QToolButton*>()) {
        if (b->property("uvFold").toBool()) {
            const bool open = b->text() == "Selection";
            if (b->isChecked() != open) b->setChecked(open);
            b->setArrowType(open ? Qt::DownArrow : Qt::RightArrow);
        }
        if (b->property("uvScaleAxis").isValid() || b->property("uvFlipAxis").isValid()) {
            QSignalBlocker hold(b);
            if (b->property("uvScaleAxis").isValid()) b->setChecked(true);
            else b->setChecked(b->property("uvFlipAxis").toInt() == 0);
        }
    }
    if (auto* scroll = findChild<QScrollArea*>("uvToolkitScroll"))
        if (auto* bar = scroll->verticalScrollBar()) bar->setValue(0);
    canvas_->set_tool("move");
    canvas_->reset_pivot();
    if (toolkit_) toolkit_->setVisible(true);
    for (QToolBar* tb : findChildren<QToolBar*>()) tb->setVisible(true);
    if (toolbar_act_) {
        QSignalBlocker hold(toolbar_act_);
        toolbar_act_->setChecked(true);
    }
    for (QSplitter* sp : findChildren<QSplitter*>()) {
        if (sp->objectName() == "uvTkSplitter") {
            const int total = sp->height();
            if (total > 200) {
                const int want = qBound(140, 330, total - 160);
                sp->setSizes({total - want, want});
            }
        } else if (sp->orientation() == Qt::Horizontal) {
            const int total = sp->width();
            if (total > 400) sp->setSizes({total - 289, 289});
        }
    }
    if (view_transform_) view_transform_->setCurrentIndex(0);
    canvas_->frame(false);
    sync_ui();
    sync_toolkit_controls();
    refresh();
    refresh_uv_sets_list();
    canvas_->update();
    Host::get()->poke();
}

void UvEditor::refresh_uv_sets_list() {
    auto* objList = findChild<QListWidget*>("uvTkObjectList");
    auto* setList = findChild<QListWidget*>("uvTkUVSetList");
    auto* setHeader = findChild<QLabel*>("uvTkUVSetHeader");
    if (!objList || !setList) return;
    // A scene change caused by a signal handler inside the lists must not clear the items it is iterating.
    if (objList->property("uvBusy").toBool() || setList->property("uvBusy").toBool()) {
        QTimer::singleShot(0, this, [this] { refresh_uv_sets_list(); });
        return;
    }
    const QSignalBlocker holdObj(objList), holdSet(setList);
    QStringList wanted;
    for (QListWidgetItem* it : objList->selectedItems()) wanted << it->data(Qt::UserRole).toString();

    struct Obj { QString target, label; };
    QVector<Obj> active;
    for (const QString& path : canvas_->mesh_paths()) {
        QString target = path;
        QString label = path.section('|', -1);
        const QJsonArray shapes = ask("listRelatives", QJsonObject{{"args", QJsonArray{path}}, {"shapes", true}, {"fullPath", true}}).toArray();
        if (!shapes.isEmpty()) {
            target = shapes.first().toString();
            label = target.section('|', -1);
        }
        bool have = false;
        for (const Obj& o : active) have = have || (o.target == target);
        if (!have) active.append({target, label});
    }
    objList->clear();
    for (const Obj& o : active) {
        auto* it = new QListWidgetItem(o.label, objList);
        it->setData(Qt::UserRole, o.target);
    }
    bool selectedAny = false;
    for (int i = 0; i < objList->count(); ++i) {
        QListWidgetItem* it = objList->item(i);
        if (wanted.contains(it->data(Qt::UserRole).toString())) {
            it->setSelected(true);
            selectedAny = true;
        }
    }
    if (!selectedAny && objList->count() > 0) objList->item(0)->setSelected(true);

    QStringList objs;
    for (QListWidgetItem* it : objList->selectedItems()) objs << it->data(Qt::UserRole).toString();
    QStringList sets;
    QString cur;
    QString header = "UV Set";
    if (objs.size() == 1) {
        for (const QJsonValue& v : ask("polyUVSet", QJsonObject{{"args", QJsonArray{objs.first()}}, {"query", true}, {"queried", QJsonArray{"allUVSets"}}}).toArray()) sets << v.toString();
        const QJsonArray c = ask("polyUVSet", QJsonObject{{"args", QJsonArray{objs.first()}}, {"query", true}, {"queried", QJsonArray{"currentUVSet"}}}).toArray();
        if (!c.isEmpty()) cur = c.first().toString();
    } else if (objs.size() > 1) {
        header = "Shared UV Set";
        bool first = true;
        for (const QString& obj : objs) {
            QStringList mine;
            for (const QJsonValue& v : ask("polyUVSet", QJsonObject{{"args", QJsonArray{obj}}, {"query", true}, {"queried", QJsonArray{"allUVSets"}}}).toArray()) mine << v.toString();
            if (first) sets = mine;
            else sets = [&] { QStringList out; for (const QString& n : sets) if (mine.contains(n)) out << n; return out; }();
            const QJsonArray c = ask("polyUVSet", QJsonObject{{"args", QJsonArray{obj}}, {"query", true}, {"queried", QJsonArray{"currentUVSet"}}}).toArray();
            const QString cc = c.isEmpty() ? QString() : c.first().toString();
            if (first) cur = cc;
            else if (cc != cur) cur.clear();
            first = false;
        }
    }
    if (setHeader) setHeader->setText(header);
    setList->clear();
    for (int i = 0; i < sets.size(); ++i) {
        auto* it = new QListWidgetItem(sets.at(i), setList);
        it->setData(Qt::UserRole, sets.at(i));
        it->setFlags(it->flags() | Qt::ItemIsEditable);
        if (i == 0) it->setToolTip("Default UV set");
        if (sets.at(i) == cur) it->setSelected(true);
    }
    auto enableBtn = [this](const char* name, bool on) {
        if (auto* b = findChild<QToolButton*>(QString::fromLatin1(name))) b->setEnabled(on);
    };
    enableBtn("uvTkUVSetCreateBtn", !objs.isEmpty());
    enableBtn("uvTkUVSetDuplicateBtn", !objs.isEmpty());
    enableBtn("uvTkUVSetCopyToBtn", objs.size() == 1);
    enableBtn("uvTkUVSetPropagateBtn", objs.size() == 1);
}

} // namespace az
