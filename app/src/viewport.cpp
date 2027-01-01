#include <QTimer>
#include "viewport.h"
#include <QDropEvent>
#include <QDragEnterEvent>
#include <QMimeData>
#include "aztek.h"
#include "host.h"
#include "icons.h"
#include "markingmenu.h"
#include "panels.h"
#include <QJsonArray>
#include <QJsonDocument>
#include <QStackedLayout>

#include <QAction>
#include <QActionGroup>
#include <QApplication>
#include <QGridLayout>
#include <QGuiApplication>
#include <QImage>
#include <QSettings>
#include <algorithm>
#include <QMenuBar>
#include <QMouseEvent>
#include <QToolBar>
#include <QVBoxLayout>
#include <QWheelEvent>
#include <QWindow>
#include <QPainter>
#include <cmath>
#include <cstring>
#include <QtGui/qguiapplication_platform.h>
#include <QExposeEvent>
#include <QOpenGLContext>
#include <QSurfaceFormat>

#ifdef Q_OS_WIN
#include <windows.h>
#endif

namespace az {

namespace {
int mods_of(Qt::KeyboardModifiers m) {
    int r = 0;
    if (m & Qt::ShiftModifier) r |= 1;
    if (m & Qt::ControlModifier) r |= 2;
    if (m & Qt::AltModifier) r |= 4;
    return r;
}
int buttons_of(Qt::MouseButtons b) {
    int r = 0;
    if (b & Qt::LeftButton) r |= 1;
    if (b & Qt::MiddleButton) r |= 2;
    if (b & Qt::RightButton) r |= 4;
    return r;
}
int button_of(Qt::MouseButton b) {
    switch (b) {
    case Qt::LeftButton: return 1;
    case Qt::MiddleButton: return 2;
    case Qt::RightButton: return 3;
    default: return 0;
    }
}
QList<ViewportWidget*>& all_views() {
    static QList<ViewportWidget*> v;
    return v;
}

// The window the OpenGL view draws on where the graphics have no Vulkan (#315): a native child of the view's own, which
// lets the input through to the view.
class GlWindow : public QWindow {
public:
    GlWindow(ViewportWidget* view, QWindow* parent) : QWindow(parent), view_(view) {
        setSurfaceType(QSurface::OpenGLSurface);
        setFlag(Qt::WindowTransparentForInput);
        setFormat(gl_format());
    }
    static QSurfaceFormat gl_format() {
        QSurfaceFormat f;
        f.setVersion(3, 3);
        f.setProfile(QSurfaceFormat::CoreProfile);
        f.setDepthBufferSize(24);
        // The samples the view starts with, as the Vulkan view takes them; the OpenGL window keeps them.
        f.setSamples(qEnvironmentVariableIsEmpty("AZTEK_MSAA") ? QSettings().value("viewport/samples", 4).toInt() : qEnvironmentVariableIntValue("AZTEK_MSAA"));
        f.setSwapBehavior(QSurfaceFormat::DoubleBuffer);
#ifndef Q_OS_MACOS
        // Not forward-compatible, so lines can be drawn wider than a pixel (manipulators, joints, the wireframe on a
        // selection). macOS has forward-compatible contexts alone.
        f.setOption(QSurfaceFormat::DeprecatedFunctions);
#endif
        if (qEnvironmentVariableIsSet("AZTEK_GL_DEBUG")) f.setOption(QSurfaceFormat::DebugContext);
        return f;
    }

protected:
    void exposeEvent(QExposeEvent*) override {
        if (isExposed()) view_->update();
    }
    // Where the window system still gives the child its input, it goes to the view, at the same place: the child
    // covers the view from its corner.
    bool event(QEvent* e) override {
        switch (e->type()) {
        case QEvent::MouseButtonPress:
        case QEvent::MouseButtonRelease:
        case QEvent::MouseButtonDblClick:
        case QEvent::MouseMove:
        case QEvent::Wheel:
        case QEvent::KeyPress:
        case QEvent::KeyRelease:
            return QCoreApplication::sendEvent(view_, e);
        default:
            return QWindow::event(e);
        }
    }

private:
    ViewportWidget* view_;
};

const void* gl_function(const char* name, void*) {
    QOpenGLContext* c = QOpenGLContext::currentContext();
    if (!c) return nullptr;
    // A function's address as a plain pointer, without a cast between the two kinds of pointer.
    QFunctionPointer f = c->getProcAddress(name);
    const void* p = nullptr;
    static_assert(sizeof(p) == sizeof(f));
    std::memcpy(&p, &f, sizeof(p));
    return p;
}
} // namespace

ViewportWidget::ViewportWidget(const QString& camera, QWidget* parent) : QWidget(parent), camera_(camera) {
    setAttribute(Qt::WA_NativeWindow);
    setAttribute(Qt::WA_PaintOnScreen);
    setAttribute(Qt::WA_NoSystemBackground);
    setAttribute(Qt::WA_OpaquePaintEvent);
    setMouseTracking(true);
    setFocusPolicy(Qt::StrongFocus);
    setMinimumSize(64, 64);
    // A camera or light middle-dragged from the Outliner: the view looks through it.
    setAcceptDrops(true);
    all_views().append(this);
    connect(Host::get(), &Host::sceneChanged, this, [this] { update(); });
}

namespace {
// What a dropped node can be looked through: a camera, or a light with a direction, as the reference allows (not a
// point or an ambient light).
bool can_look_through(const QString& node) {
    QJsonArray shapes = ask("listRelatives", QJsonObject{{"args", QJsonArray{node}}, {"shapes", true}, {"fullPath", true}}).toArray();
    QStringList types;
    for (const QJsonValue& v : shapes) types << ask("nodeType", QJsonObject{{"args", QJsonArray{v.toString()}}}).toString();
    types << ask("nodeType", QJsonObject{{"args", QJsonArray{node}}}).toString();
    for (const QString& t : types) {
        if (t == "camera" || t == "spotLight" || t == "directionalLight" || t == "areaLight" || t == "volumeLight") return true;
        if (t.startsWith("aiAreaLight") || t == "aiPhotometricLight" || t == "aiMeshLight") return true;
    }
    return false;
}
} // namespace

void ViewportWidget::dragEnterEvent(QDragEnterEvent* e) {
    if (e->mimeData()->hasFormat("application/x-aztek-material")) {
        e->acceptProposedAction();
        return;
    }
    const QString node = e->mimeData()->text().trimmed();
    if (!node.isEmpty() && !node.contains('\n') && can_look_through(node)) e->acceptProposedAction();
    else e->ignore();
}

void ViewportWidget::dropEvent(QDropEvent* e) {
    if (e->mimeData()->hasFormat("application/x-aztek-material")) {
        const QString material = QString::fromUtf8(e->mimeData()->data("application/x-aztek-material"));
        if (!ask("ls", QJsonObject{{"materials", true}}).toArray().contains(material)) return;
        const QPointF pixel = e->position() * devicePixelRatioF();
        const QString hit = take(aztek_view_hit(id_, pixel.x(), pixel.y()));
        if (hit.isEmpty()) return;
        const QJsonArray target{hit};
        if (ask("listRelatives", QJsonObject{{"args", target}, {"shapes", true}, {"type", "mesh"}}).toArray().isEmpty()) return;
        // Pass the target explicitly so an existing multi-selection is left alone.
        if (!az::exec("hyperShade", QJsonObject{{"args", target}, {"assign", material}}).isUndefined())
            e->acceptProposedAction();
        return;
    }
    const QString node = e->mimeData()->text().trimmed();
    if (!can_look_through(node)) return;
    e->acceptProposedAction();
    // This view, not the last one used: the one it was dropped on.
    set("camera", QString::fromUtf8(QJsonDocument(QJsonArray{node}).toJson(QJsonDocument::Compact)).mid(1).chopped(1));
    emit activated(this);
}

ViewportWidget::~ViewportWidget() {
    all_views().removeAll(this);
    // An OpenGL view lets go of its buffers and programs in its own context.
    if (gl_ctx_ && id_) gl_ctx_->makeCurrent(gl_win_);
    if (id_) aztek_view_destroy(id_);
    if (gl_ctx_) gl_ctx_->doneCurrent();
}

void ViewportWidget::ensure_gl() {
    if (gl_win_) return;
    // The view's own native window holds the child, as it holds Vulkan's surface.
    winId();
    gl_win_ = new GlWindow(this, windowHandle());
    gl_win_->setGeometry(0, 0, width(), height());
    gl_win_->create();
    gl_ctx_ = new QOpenGLContext(this);
    gl_ctx_->setFormat(GlWindow::gl_format());
    if (!gl_ctx_->create() || !gl_ctx_->makeCurrent(gl_win_)) {
        error_ = tr("OpenGL 3.3 could not start");
        delete gl_ctx_;
        gl_ctx_ = nullptr;
        delete gl_win_;
        gl_win_ = nullptr;
        setAttribute(Qt::WA_PaintOnScreen, false);
        setAttribute(Qt::WA_NoSystemBackground, false);
        update();
        return;
    }
    const double dpr = devicePixelRatioF();
    const QByteArray cam = camera_.toUtf8();
    gl_size_ = QSize(int(width() * dpr), int(height() * dpr));
    id_ = aztek_view_create_gl(gl_function, nullptr, gl_size_.width(), gl_size_.height(), std::max(1, gl_ctx_->format().samples()), dpr, cam.constData());
    gl_ctx_->doneCurrent();
    if (!id_) {
        error_ = take(aztek_view_error());
        if (error_.isEmpty()) error_ = tr("OpenGL could not start");
        gl_win_->hide();
        setAttribute(Qt::WA_PaintOnScreen, false);
        setAttribute(Qt::WA_NoSystemBackground, false);
        update();
        return;
    }
    gl_win_->show();
    for (auto it = pending_.begin(); it != pending_.end(); ++it) aztek_view_set(id_, it.key().section(':', 0, 0).toUtf8().constData(), it.value().toUtf8().constData());
    pending_.clear();
    update();
}

// The OpenGL view's context current on its window, ready for a frame.
bool ViewportWidget::gl_begin() {
    if (!id_ || !gl_ctx_ || !gl_win_ || !gl_win_->isExposed()) return false;
    if (!gl_ctx_->makeCurrent(gl_win_)) return false;
    gl_frame();
    return true;
}

void ViewportWidget::gl_frame() {
    const double dpr = devicePixelRatioF();
    aztek_view_gl_target(id_, gl_ctx_->defaultFramebufferObject(), std::max(1, gl_ctx_->format().samples()));
    const QSize now(int(width() * dpr), int(height() * dpr));
    if (now != gl_size_) {
        gl_size_ = now;
        aztek_view_resize(id_, now.width(), now.height());
    }
}

void ViewportWidget::ensure() {
    if (id_ || !isVisible()) return;
    // No Vulkan here (or AZTEK_VIEWPORT=opengl): the view draws with OpenGL.
    if (aztek_view_wants_gl()) {
        if (error_.isEmpty()) ensure_gl();
        return;
    }
    double dpr = devicePixelRatioF();
    int w = int(width() * dpr), h = int(height() * dpr);
    QByteArray cam = camera_.toUtf8();
#if defined(Q_OS_WIN)
    id_ = aztek_view_create(AZTEK_WIN32, nullptr, quint64(winId()), (void*)GetModuleHandleW(nullptr), w, h, dpr, cam.constData());
#elif defined(Q_OS_LINUX)
    if (auto* x11 = qApp->nativeInterface<QNativeInterface::QX11Application>()) {
        id_ = aztek_view_create(AZTEK_XCB, (void*)x11->connection(), quint64(winId()), nullptr, w, h, dpr, cam.constData());
    } else {
        log("// Error: viewport: run on X11 (QT_QPA_PLATFORM=xcb) //", 2);
    }
#elif defined(Q_OS_MACOS)
    // winId() is the widget's NSView; Vulkan draws to a Metal layer on it through MoltenVK.
    id_ = aztek_view_create(AZTEK_APPKIT, nullptr, quint64(winId()), nullptr, w, h, dpr, cam.constData());
#endif
    if (!id_ && error_.isEmpty() && aztek_view_wants_gl()) {
        // Vulkan didn't start: the view draws with OpenGL instead (#315).
        ensure_gl();
        return;
    }
    if (!id_ && error_.isEmpty()) {
        // Nothing to draw with: paint the reason with Qt instead of leaving the panel black.
        QString e = take(aztek_view_error());
        if (!e.isEmpty()) {
            error_ = e;
            setAttribute(Qt::WA_PaintOnScreen, false);
            setAttribute(Qt::WA_NoSystemBackground, false);
            update();
        }
    }
    if (id_) {
        for (auto it = pending_.begin(); it != pending_.end(); ++it) aztek_view_set(id_, it.key().section(':', 0, 0).toUtf8().constData(), it.value().toUtf8().constData());
        pending_.clear();
        watch_harold();
        update();
    }
}

void ViewportWidget::showEvent(QShowEvent*) {
    ensure();
}

void ViewportWidget::paint_error() {
    QPainter p(this);
    p.fillRect(rect(), QColor(64, 64, 64));
    p.setPen(QColor(220, 220, 220));
    QFont f = font();
    p.setFont(f);
    const QString text = tr("No picture: neither Vulkan nor OpenGL 3.3 could start (%1).\n\n"
                            "The viewport draws with Vulkan, or with OpenGL where there is no Vulkan, which come with your graphics card's own driver. "
                            "Installing the latest driver from the card's maker (NVIDIA, AMD or Intel) usually fixes it. "
                            "On a laptop with two graphics chips, choose the NVIDIA or AMD one for Aztek in the system's graphics settings.\n\n"
                            "Everything else works without it: the Outliner, Channel Box, Attribute Editor, Script Editor and the menus.")
                             .arg(error_);
    const int m = 16;
    p.drawText(rect().adjusted(m, m, -m, -m), Qt::AlignCenter | Qt::TextWordWrap, text);
}

void ViewportWidget::paintEvent(QPaintEvent*) {
    if (!id_ && !error_.isEmpty()) {
        paint_error();
        return;
    }
#ifdef Q_OS_MACOS
    // Cocoa can paint synchronously while committing a layer transaction. Submit Metal frames after it returns,
    // otherwise presenting the frame can keep that transaction painting and starve the application's event loop.
    if (render_queued_) return;
    render_queued_ = true;
    QTimer::singleShot(0, this, [this] {
        render_queued_ = false;
        if (isVisible()) render_frame();
    });
#else
    render_frame();
#endif
}

void ViewportWidget::render_frame() {
    ensure();
    if (id_ && menu_overlay_dirty_) {
        menu_overlay_dirty_ = false;
        QPoint offset;
        const QImage menu = paint_menu_overlays(this, offset);
        aztek_view_menu_overlay(id_, offset.x(), offset.y(), menu.width(), menu.constBits(), size_t(menu.sizeInBytes()));
    }
    QElapsedTimer t;
    t.start();
    if (gl_win_) {
        if (gl_begin()) {
            aztek_view_render(id_);
            gl_ctx_->swapBuffers(gl_win_);
        }
    } else if (id_) {
        aztek_view_render(id_);
    }
    profile_line(QString("render %1").arg(camera_), t);
}

void ViewportWidget::menu_overlay_changed() {
    if (menu_overlay_dirty_) return;
    menu_overlay_dirty_ = true;
    update();
}

void ViewportWidget::resizeEvent(QResizeEvent*) {
    menu_overlay_changed();
    if (gl_win_) {
        // The child takes the new size; the view reads it at its next frame.
        gl_win_->setGeometry(0, 0, width(), height());
        update();
        return;
    }
    if (!id_) return;
    double dpr = devicePixelRatioF();
    aztek_view_resize(id_, int(width() * dpr), int(height() * dpr));
    update();
}

bool ViewportWidget::event(QEvent* e) {
    return QWidget::event(e);
}

namespace {
// The host's cheap selection change counters: no scene query and no flattening of component selections.
struct SelectionRevision {
    quint64 objects = 0;
    quint64 components = 0;
    bool operator!=(const SelectionRevision& other) const {
        return objects != other.objects || components != other.components;
    }
};

SelectionRevision selection_revision() {
    return {quint64(aztek_object_selection_serial()), quint64(aztek_component_selection_serial())};
}
} // namespace

void ViewportWidget::mouse(int kind, QMouseEvent* e) {
    if (!id_) return;
    // Only a left selection gesture with a Channel Box pick needs the revision. Alt, middle and right navigation
    // skip it, as does any event with no picked channel.
    const bool track = e->button() == Qt::LeftButton && !(e->modifiers() & Qt::AltModifier) && !selected_channels().isEmpty();
    const SelectionRevision before = track ? selection_revision() : SelectionRevision{};
    double dpr = devicePixelRatioF();
    QPointF p = e->position() * dpr;
    QElapsedTimer t;
    t.start();
    int r = aztek_view_mouse(id_, kind, kind == 1 ? 0 : button_of(e->button()), p.x(), p.y(), mods_of(e->modifiers()), buttons_of(e->buttons()));
    profile_line(QString("mouse %1").arg(kind), t);
    // A left press, release, double click or marquee that changes the selection lets the Channel Box pick go; one that
    // leaves the selection alone keeps it so a middle drag still slides the picked channel.
    if (track && selection_revision() != before) clear_channel_selection();
    if (r) update();
}

namespace {
QList<bool> channel_plugs_slideable(const QStringList& plugs);
}

void ViewportWidget::mousePressEvent(QMouseEvent* e) {
    flush_move();
    setFocus();
    emit activated(this);
    // Right button without Alt opens the marking menu; Alt+right dollies.
    if (e->button() == Qt::RightButton && !(e->modifiers() & Qt::AltModifier)) {
        // On the ViewCube, the cube's own menu.
        const QPointF at = e->position() * devicePixelRatioF();
        if (id_ && aztek_view_on_cube(id_, at.x(), at.y())) {
            if (aztek_view_mouse(id_, 0, 3, at.x(), at.y(), mods_of(e->modifiers()), buttons_of(e->buttons()))) update();
            return;
        }
        emit rightClick(e->globalPosition().toPoint(), mods_of(e->modifiers()));
        return;
    }
    if (e->button() == Qt::MiddleButton && !(e->modifiers() & Qt::AltModifier) && !selected_channels().isEmpty()
        && get("pivotMode") != "true" && channel_box_manipulators() != 0) {
        QJsonArray sel = state()["selection"].toArray();
        slide_plugs_.clear();
        QList<QPair<QString, double>> candidates;
        auto add_candidate = [&](const QString& plug) {
            QJsonValue v = ask("getAttr", QJsonObject{{"args", QJsonArray{plug}}});
            if (v.isDouble()) candidates.append({plug, v.toDouble()});
        };
        QStringList inputs = selected_input_plugs();
        for (const QString& plug : inputs) add_candidate(plug);
        for (const QJsonValue& o : sel)
            for (const QString& a : selected_channels()) {
                bool taken = false;
                for (const QString& plug : inputs) taken = taken || plug.endsWith("." + a);
                if (taken) continue;
                add_candidate(o.toString().section('.', 0, 0) + "." + a);
            }
        if (!candidates.isEmpty()) {
            QStringList names;
            for (const auto& candidate : candidates) names << candidate.first;
            const QList<bool> slideable = channel_plugs_slideable(names);
            for (int i = 0; i < candidates.size(); ++i)
                if (slideable.value(i, true)) slide_plugs_.append(candidates[i]);
        }
        if (!slide_plugs_.isEmpty()) {
            sliding_ = true;
            slide_start_ = e->position();
            slide_applied_ = 0;
            return;
        }
    }
    mouse(0, e);
}

namespace {
// The core answers which plugs can slide: locked, plainly connected and layer-driven ones cannot; keyed channels and
// animation layer or mute routing can, as setAttr holds or keys them at the current frame.
QList<bool> channel_plugs_slideable(const QStringList& plugs) {
    QJsonArray names;
    for (const QString& p : plugs) names.append(p);
    const QByteArray arg = QJsonDocument(names).toJson(QJsonDocument::Compact);
    char* raw = aztek_query("uiChannelSlideable", arg.constData());
    const QString text = raw ? QString::fromUtf8(raw) : QString();
    if (raw) aztek_free(raw);
    const QJsonArray out = QJsonDocument::fromJson(text.toUtf8()).array();
    QList<bool> flags;
    for (const QJsonValue& v : out) flags << v.toBool();
    while (flags.size() < plugs.size()) flags << true; // a missing plug or a failed query is left to fail in setAttr
    return flags;
}
} // namespace

int apply_channel_slide(const QList<QPair<QString, double>>& plugs, double delta, bool final) {
    QStringList names;
    for (const auto& p : plugs) names << p.first;
    const QList<bool> slideable = channel_plugs_slideable(names);
    QList<QPair<QString, double>> live;
    for (int i = 0; i < plugs.size(); ++i)
        if (slideable.value(i, true)) live.append(plugs[i]);
    if (live.isEmpty()) return 0;
    // A preview owns at most one undo entry, even for more plugs than the preview history holds.
    const auto before = aztek_newest_undo_id();
    const bool group = live.size() > 1;
    auto run = final ? exec : exec_quiet;
    if (group) run("undoInfo", QJsonObject{{"openChunk", true}, {"chunkName", "Channel Box Slider"}});
    for (const auto& [plug, start] : live)
        run("setAttr", QJsonObject{{"args", QJsonArray{plug, start + delta}}});
    if (group) run("undoInfo", QJsonObject{{"closeChunk", true}});
    return !final && aztek_newest_undo_id() != before ? 1 : 0;
}

void ViewportWidget::slide_to(double dx, bool final) {
    for (int i = 0; i < slide_applied_; ++i) aztek_retract();
    slide_applied_ = 0;
    // A tenth per pixel; Ctrl for fine steps, Shift for coarse, as the reference's slider.
    double step = (QGuiApplication::keyboardModifiers() & Qt::ControlModifier) ? 0.01 : (QGuiApplication::keyboardModifiers() & Qt::ShiftModifier) ? 1.0 : 0.1;
    // The Channel Box's live Settings: Slowest, Slow, Medium (the default) or Fast, and Hyperbolic, which speeds up the
    // further the drag goes (#137).
    static const double speeds[] = {0.1, 0.5, 1.0, 2.0};
    step *= speeds[std::clamp(channel_box_speed(), 0, 3)];
    if (channel_box_hyperbolic()) dx = dx * (1.0 + std::abs(dx) / 50.0);
    if (dx == 0) {
        Host::get()->poke();
        return;
    }
    slide_applied_ = apply_channel_slide(slide_plugs_, dx * step, final);
    Host::get()->poke();
    update();
}

void ViewportWidget::mouseMoveEvent(QMouseEvent* e) {
    if (sliding_) {
        slide_to(std::round(e->position().x() - slide_start_.x()), false);
        return;
    }
    queue_move(e);
}

void ViewportWidget::queue_move(QMouseEvent* e) {
    move_at_ = e->position() * devicePixelRatioF();
    move_mods_ = mods_of(e->modifiers());
    move_buttons_ = buttons_of(e->buttons());
    if (move_queued_) return;
    move_queued_ = true;
    QTimer::singleShot(0, this, [this] { flush_move(); });
}

void ViewportWidget::flush_move() {
    if (!move_queued_) return;
    move_queued_ = false;
    if (!id_) return;
    const bool track = (move_buttons_ & 1) != 0 && (move_mods_ & 4) == 0 && !selected_channels().isEmpty();
    const SelectionRevision before = track ? selection_revision() : SelectionRevision{};
    QElapsedTimer t;
    t.start();
    int r = aztek_view_mouse(id_, 1, 0, move_at_.x(), move_at_.y(), move_mods_, move_buttons_);
    profile_line("mouse 1", t);
    if (track && selection_revision() != before) clear_channel_selection();
    if (r) update();
}
void ViewportWidget::mouseReleaseEvent(QMouseEvent* e) {
    flush_move();
    if (sliding_ && e->button() == Qt::MiddleButton) {
        sliding_ = false;
        slide_to(std::round(e->position().x() - slide_start_.x()), true);
        return;
    }
    if (e->button() == Qt::RightButton && !(e->modifiers() & Qt::AltModifier)) return;
    mouse(2, e);
    Host::get()->poke();
}

void ViewportWidget::mouseDoubleClickEvent(QMouseEvent* e) {
    flush_move();
    if (e->modifiers() & Qt::AltModifier) return;
    mouse(3, e);
    Host::get()->poke();
}

void ViewportWidget::leaveEvent(QEvent*) {
    flush_move();
    if (id_ && aztek_view_leave(id_)) update();
}

void ViewportWidget::wheelEvent(QWheelEvent* e) {
    if (!id_) return;
    aztek_view_wheel(id_, e->angleDelta().y() / 8.0);
    update();
}

void ViewportWidget::set(const QString& key, const QString& json) {
    if (!id_) ensure();
    if (!id_) {
        // One-shot requests mean nothing later. `disp` merges, so its pieces each wait under their own key.
        if (key == "frame" || key == "home" || key == "viewUndo" || key == "viewRedo" || key == "isolate") return;
        pending_[key == "disp" ? "disp:" + json : key] = json;
        return;
    }
    aztek_view_set(id_, key.toUtf8().constData(), json.toUtf8().constData());
    if (key == "renderer") watch_harold();
    update();
}

void ViewportWidget::show_notice(const QString& text) {
    set("notice", QString::fromUtf8(QJsonDocument(QJsonArray{text}).toJson(QJsonDocument::Compact)).mid(1).chopped(1));
    if (!notice_timer_) {
        notice_timer_ = new QTimer(this);
        notice_timer_->setSingleShot(true);
        connect(notice_timer_, &QTimer::timeout, this, [this] { set("notice", "\"\""); });
    }
    notice_timer_->start(6000);
}

bool viewport_render_blocks() {
    ViewportWidget* rendering = nullptr;
    for (ViewportWidget* v : all_views())
        if (v->id() && aztek_view_harold(v->id()) >= 0) rendering = v;
    if (!rendering) return false;
    const QString text = "Viewport render needs to be stopped before rendering in RenderView";
    log("// Error: " + text + " //", 2);
    // Said in the view he renders, or in those there are to see when that one is hidden.
    for (ViewportWidget* v : all_views())
        if (v->id() && v->isVisible() && (v == rendering || !rendering->isVisible())) v->show_notice(text);
    return true;
}

void ViewportWidget::watch_harold() {
    if (!id_ || aztek_view_harold(id_) < 0) return;
    if (!harold_timer_) {
        harold_timer_ = new QTimer(this);
        harold_timer_->setInterval(33);
        connect(harold_timer_, &QTimer::timeout, this, [this] {
            // A dialog's event loop on top of a suspended command: nothing is asked of the core until it returns.
            if (aztek_ui_in_hook()) return;
            const int more = id_ ? aztek_view_harold(id_) : -1;
            // Another renderer draws it now, chosen here or because another view took Harold: once more, without him.
            if (more < 0) harold_timer_->stop();
            if (more != 0 && isVisible()) update();
        });
    }
    harold_timer_->start();
}

QString ViewportWidget::get(const QString& key) const {
    if (!id_) return QString();
    return take(aztek_view_get(id_, key.toUtf8().constData()));
}

bool ViewportWidget::capture(const QString& path) {
    ensure();
    if (gl_win_) {
        if (!id_ || !gl_ctx_ || !gl_ctx_->makeCurrent(gl_win_)) return false;
        gl_frame();
        const bool ok = aztek_view_capture(id_, path.toUtf8().constData());
        gl_ctx_->doneCurrent();
        return ok;
    }
    return id_ && aztek_view_capture(id_, path.toUtf8().constData());
}

// ---------------------------------------------------------------------------------------------------------------------

ModelPanel::ModelPanel(const QString& camera, QWidget* parent) : QWidget(parent) {
    setFocusPolicy(Qt::StrongFocus);
    auto* lay = new QVBoxLayout(this);
    lay->setContentsMargins(0, 0, 0, 0);
    lay->setSpacing(0);
    menus_ = new QMenuBar(this);
    menus_->setNativeMenuBar(false);
    menus_->setObjectName("panelMenus");
    bar_ = new QToolBar(this);
    bar_->setObjectName("panelBar");
    bar_->setIconSize(QSize(18, 18));
    view_ = new ViewportWidget(camera, this);
    lay->addWidget(menus_);
    lay->addWidget(bar_);
    stack_ = new QStackedLayout();
    stack_->addWidget(view_);
    lay->addLayout(stack_, 1);
    build_menus();
}

// ---------------------------------------------------------------------------------------------------------------------

PanelLayout::PanelLayout(QWidget* parent) : QWidget(parent) {
    grid_ = new QGridLayout(this);
    grid_->setContentsMargins(0, 0, 0, 0);
    grid_->setSpacing(3);
    auto divider = [this](Qt::CursorShape cursor, const QString& name) {
        auto* widget = new QWidget(this);
        widget->setCursor(cursor);
        widget->setAccessibleName(name);
        widget->setAutoFillBackground(true);
        widget->setBackgroundRole(QPalette::Mid);
        widget->installEventFilter(this);
        widget->hide();
        return widget;
    };
    row_divider_ = divider(Qt::SplitVCursor, tr("Resize upper and lower panels"));
    column_divider_ = divider(Qt::SplitHCursor, tr("Resize left and right panels"));
    // The reference's four views: top, persp / front, side. Single view starts on persp.
    for (const char* cam : {"top", "persp", "front", "side"}) {
        auto* p = new ModelPanel(cam, this);
        connect(p->view(), &ViewportWidget::rightClick, this, &PanelLayout::rightClick);
        connect(p->view(), &ViewportWidget::activated, this, [this](ViewportWidget* v) { last_ = v; });
        panels_.append(p);
    }
    focus_ = 1;
    relayout();
}

bool PanelLayout::event(QEvent* e) {
    const bool handled = QWidget::event(e);
    if (row_divider_ && column_divider_ && (e->type() == QEvent::LayoutRequest || e->type() == QEvent::Resize))
        position_dividers();
    return handled;
}

bool PanelLayout::eventFilter(QObject* object, QEvent* e) {
    if (object != row_divider_ && object != column_divider_) return QWidget::eventFilter(object, e);
    const bool row = object == row_divider_;
    if (e->type() == QEvent::MouseButtonPress) {
        auto* mouse = static_cast<QMouseEvent*>(e);
        if (mouse->button() != Qt::LeftButton) return false;
        const QPoint point = mouse->position().toPoint();
        divider_offset_ = row ? point.y() : point.x();
        return true;
    }
    if (e->type() == QEvent::MouseMove) {
        auto* mouse = static_cast<QMouseEvent*>(e);
        if (!(mouse->buttons() & Qt::LeftButton)) return false;
        const QPoint point = mapFromGlobal(mouse->globalPosition().toPoint());
        const int span = qMax(1, (row ? height() : width()) - grid_->spacing());
        const int target = (row ? point.y() : point.x()) - divider_offset_;
        const int share = qBound(1, qRound(100.0 * target / span), 99);
        if (row) {
            if (top_share_ == share) return true;
            top_share_ = share;
            grid_->setRowStretch(0, share);
            grid_->setRowStretch(1, 100 - share);
        } else {
            if (left_share_ == share) return true;
            left_share_ = share;
            grid_->setColumnStretch(0, share);
            grid_->setColumnStretch(1, 100 - share);
        }
        grid_->activate();
        position_dividers();
        return true;
    }
    return QWidget::eventFilter(object, e);
}

void PanelLayout::position_dividers() {
    const QRect first = grid_->cellRect(0, 0);
    const QRect bottom = grid_->cellRect(1, 0);
    const int gap_y = first.bottom() + 1;
    row_divider_->setGeometry(0, gap_y, width(), bottom.top() - gap_y);
    row_divider_->setVisible(kind_ >= 2 && row_divider_->height() > 0);

    const QRect right = grid_->cellRect(0, 1);
    const int gap_x = first.right() + 1;
    // Only the row with side-by-side panels has a column divider in a three-pane layout.
    const int top = kind_ == 5 ? bottom.top() : 0;
    const int end = kind_ == 3 ? gap_y : height();
    column_divider_->setGeometry(gap_x, top, right.left() - gap_x, end - top);
    column_divider_->setVisible(kind_ != 0 && kind_ != 2 && !column_divider_->geometry().isEmpty());
}

void PanelLayout::relayout() {
    // Hiding the view that has the keyboard hands it to whatever comes next in the window (the menu set box, which
    // then opens on the next Space). The keyboard stays with the views.
    QWidget* had = QApplication::focusWidget();
    const bool ours = had && (had == this || isAncestorOf(had));
    struct Refocus {
        PanelLayout* l;
        bool on;
        ~Refocus() {
            if (!on) return;
            if (ViewportWidget* v = l->active()) v->setFocus(Qt::OtherFocusReason);
        }
    } refocus{this, ours};
    for (auto* p : panels_) {
        grid_->removeWidget(p);
        p->hide();
    }
    for (int i = 0; i < 2; ++i) {
        grid_->setRowStretch(i, 0);
        grid_->setColumnStretch(i, 0);
    }
    // The panel in focus comes first in the layouts with fewer panes than views.
    QList<ModelPanel*> order{panels_[focus_]};
    for (auto* p : panels_)
        if (p != panels_[focus_]) order << p;
    auto place = [this](ModelPanel* p, int r, int c, int rs, int cs) {
        grid_->addWidget(p, r, c, rs, cs);
        p->show();
        for (int i = r; i < r + rs; ++i) grid_->setRowStretch(i, 1);
        for (int i = c; i < c + cs; ++i) grid_->setColumnStretch(i, 1);
    };
    switch (kind_) {
    case 0: place(order[0], 0, 0, 1, 1); break;
    case 1: place(order[0], 0, 0, 1, 1); place(order[1], 0, 1, 1, 1); break;
    case 2: place(order[0], 0, 0, 1, 1); place(order[1], 1, 0, 1, 1); break;
    case 3: place(order[0], 0, 0, 1, 1); place(order[1], 0, 1, 1, 1); place(order[2], 1, 0, 1, 2); break;
    case 5: place(order[0], 0, 0, 1, 2); place(order[1], 1, 0, 1, 1); place(order[2], 1, 1, 1, 1); break;
    default:
        for (int i = 0; i < 4; ++i) place(panels_[i], i / 2, i % 2, 1, 1);
    }
    if (kind_ >= 2) {
        grid_->setRowStretch(0, top_share_);
        grid_->setRowStretch(1, 100 - top_share_);
    }
    if (kind_ != 0 && kind_ != 2) {
        grid_->setColumnStretch(0, left_share_);
        grid_->setColumnStretch(1, 100 - left_share_);
    }
    grid_->activate();
    position_dividers();
}

void PanelLayout::set_single(bool single) {
    set_layout(single ? 0 : 4);
}

void PanelLayout::set_layout(int kind, int top_share, int left_share) {
    layout_before_single_.clear();
    if (kind_ != 0) {
        last_multi_ = kind_;
        last_multi_focus_ = focus_;
    }
    kind_ = kind;
    top_share_ = top_share;
    left_share_ = left_share;
    relayout();
}

void PanelLayout::set_editor_layout(int kind, const QStringList& types, int top_share, int left_share) {
    if (kind == 0) {
        if (kind_ != 0) {
            layout_before_single_ = state_json();
        }
        focus_ = 1;
        kind_ = 0;
        panels_[focus_]->set_panel_type("model");
        last_ = panels_[focus_]->view();
        last_->set("camera", "\"persp\"");
        relayout();
        return;
    }
    // The perspective viewport keeps its camera in every preset, including when another pane comes first.
    focus_ = types.first() == "model" ? 1 : 0;
    const QList<ModelPanel*> order{panels_[focus_], panels_[1 - focus_], panels_[2], panels_[3]};
    for (int i = 0; i < types.size(); ++i) {
        const QString& type = types[i];
        order[i]->set_panel_type(type);
        if (type == "model") {
            last_ = order[i]->view();
            last_->set("camera", "\"persp\"");
        }
    }
    set_layout(kind, top_share, left_share);
}

void PanelLayout::toggle() {
    if (kind_ == 0) {
        if (!layout_before_single_.isEmpty()) {
            const QString previous = layout_before_single_;
            restore_json(previous);
            return;
        }
        kind_ = last_multi_;
        focus_ = last_multi_focus_;
    } else {
        last_multi_focus_ = focus_;
        ViewportWidget* a = active();
        for (int i = 0; i < panels_.size(); ++i)
            if (panels_[i]->view() == a) focus_ = i;
        last_multi_ = kind_;
        kind_ = 0;
    }
    relayout();
}

QString PanelLayout::state_json() const {
    QJsonArray ps;
    for (auto* p : panels_) ps.append(QJsonObject{{"camera", p->view()->get("camera").remove('"')}, {"type", p->panel_type()}});
    return QString::fromUtf8(QJsonDocument(QJsonObject{{"kind", kind_}, {"focus", focus_}, {"panels", ps},
        {"topShare", top_share_}, {"leftShare", left_share_}}).toJson(QJsonDocument::Compact));
}

void PanelLayout::restore_json(const QString& json) {
    layout_before_single_.clear();
    QJsonObject o = QJsonDocument::fromJson(json.toUtf8()).object();
    QJsonArray ps = o["panels"].toArray();
    for (int i = 0; i < panels_.size() && i < ps.size(); ++i) {
        QJsonObject p = ps[i].toObject();
        panels_[i]->set_panel_type(p["type"].toString("model"));
        if (!p["camera"].toString().isEmpty()) panels_[i]->view()->set("camera", "\"" + p["camera"].toString() + "\"");
    }
    focus_ = qBound(0, o["focus"].toInt(1), int(panels_.size()) - 1);
    kind_ = o["kind"].toInt(0);
    top_share_ = qBound(1, o["topShare"].toInt(50), 99);
    left_share_ = qBound(1, o["leftShare"].toInt(50), 99);
    relayout();
}

ViewportWidget* PanelLayout::active() const {
    QPoint g = QCursor::pos();
    for (auto* p : panels_) {
        ViewportWidget* v = p->view();
        if (v->isVisible() && v->rect().contains(v->mapFromGlobal(g))) {
            last_ = v;
            return v;
        }
    }
    if (last_ && last_->isVisible()) return last_;
    for (auto* p : panels_)
        if (p->view()->isVisible()) return p->view();
    return panels_[focus_]->view();
}

ModelPanel* PanelLayout::panel_at(QPoint global) const {
    for (auto* p : panels_)
        if (p->isVisible() && p->rect().contains(p->mapFromGlobal(global))) return p;
    for (auto* p : panels_)
        if (p->view() == last_ && p->isVisible()) return p;
    return panels_[focus_];
}

QList<ViewportWidget*> PanelLayout::views() const {
    QList<ViewportWidget*> out;
    for (auto* p : panels_) out.append(p->view());
    return out;
}

void PanelLayout::redraw_all() {
    for (auto* p : panels_) p->view()->update();
}

void PanelLayout::set_all(const QString& key, const QString& json) {
    for (auto* p : panels_)
        if (p->isVisible() && p->view()->isVisible()) p->view()->set(key, json);
}

} // namespace az
