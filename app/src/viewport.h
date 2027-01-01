// Model panels: a native child window the Rust renderer draws into, with the reference's panel menus and icon bar above it.
#pragma once
#include <functional>
#include <QHash>
#include <QStringList>
#include <QSize>
#include <QWidget>

class QStackedLayout;
class QTimer;
class QOpenGLContext;
class QWindow;
class QMenuBar;
class QToolBar;
class QGridLayout;

namespace az {

// Returns the number of preview edits to retract before the next slider update.
int apply_channel_slide(const QList<QPair<QString, double>>& plugs, double delta, bool final);

// Whether Harold renders a viewport, so the Render View may not render: the view says so in red.
bool viewport_render_blocks();

class ViewportWidget : public QWidget {
    Q_OBJECT
    Q_PROPERTY(int viewId READ id CONSTANT)
public:
    explicit ViewportWidget(const QString& camera, QWidget* parent = nullptr);
    ~ViewportWidget() override;
    int id() const { return id_; }
    // Vulkan, or OpenGL where there is no Vulkan (#315), draws on the native window; Qt paints it only to say why there
    // is no picture.
    QPaintEngine* paintEngine() const override { return error_.isEmpty() ? nullptr : QWidget::paintEngine(); }
    void set(const QString& key, const QString& json);
    QString get(const QString& key) const;
    QString camera() const { return camera_; }
    bool capture(const QString& path);
    void menu_overlay_changed();
    // A red line at the top of the view for a few seconds.
    void show_notice(const QString& text);
signals:
    void rightClick(QPoint global, int mods);
    void activated(ViewportWidget* self);
protected:
    void showEvent(QShowEvent*) override;
    void paintEvent(QPaintEvent*) override;
    void resizeEvent(QResizeEvent*) override;
    void mousePressEvent(QMouseEvent*) override;
    void mouseMoveEvent(QMouseEvent*) override;
    void mouseReleaseEvent(QMouseEvent*) override;
    void mouseDoubleClickEvent(QMouseEvent*) override;
    void leaveEvent(QEvent*) override;
    void wheelEvent(QWheelEvent*) override;
    bool event(QEvent*) override;
    void dragEnterEvent(QDragEnterEvent*) override;
    void dropEvent(QDropEvent*) override;
private:
    void ensure();
    void paint_error();
    // With OpenGL, the view draws on a child window of its own, which takes no input, in a context of its own.
    void ensure_gl();
    bool gl_begin();
    void gl_frame();
    QWindow* gl_win_ = nullptr;
    QOpenGLContext* gl_ctx_ = nullptr;
    // The size the OpenGL view last drew at, in physical pixels.
    QSize gl_size_;
    QString error_;
    void render_frame();
    // Looks for more of Harold's picture while he draws this view.
    QTimer* harold_timer_ = nullptr;
    void watch_harold();
    QTimer* notice_timer_ = nullptr;
    bool menu_overlay_dirty_ = true;
#ifdef Q_OS_MACOS
    bool render_queued_ = false;
#endif
    void mouse(int kind, QMouseEvent* e);
    // Moves are handled once per pass of the event loop, the latest one: a fast mouse sends hundreds a second, and
    // each would evaluate the scene for a place the pointer has already left.
    void queue_move(QMouseEvent* e);
    void flush_move();
    bool move_queued_ = false;
    QPointF move_at_;
    int move_mods_ = 0, move_buttons_ = 0;
    // Settings sent before the view's surface exists, latest per key.
    QHash<QString, QString> pending_;
    int id_ = 0;
    QString camera_;
    bool rmb_pending_ = false;
    QPoint rmb_pos_;
    // The reference's virtual slider: middle-drag with channels picked in the channel box changes them.
    bool sliding_ = false;
    QPointF slide_start_;
    QList<QPair<QString, double>> slide_plugs_;
    int slide_applied_ = 0;
    void slide_to(double dx, bool final);
};

class ModelPanel : public QWidget {
    Q_OBJECT
public:
    explicit ModelPanel(const QString& camera, QWidget* parent = nullptr);
    ViewportWidget* view() const { return view_; }
    QList<QAction*> panel_menu_actions() const;
    // What the panel shows: the model view or an editor.
    void set_panel_type(const QString& type);
    QString panel_type() const { return type_; }
private:
    void build_menus();
    QMenuBar* menus_;
    QToolBar* bar_;
    // Anti-aliasing from the toolbar: on or off, and a button to keep in step.
    std::function<void(bool)> aa_apply_;
    std::function<void(QAction*)> aa_register_;
    ViewportWidget* view_;
    QStackedLayout* stack_ = nullptr;
    QHash<QString, QWidget*> others_;
    QString type_ = "model";
};

// The central area: one panel, or the four views. Tracks the panel under the cursor for hotkeys.
class PanelLayout : public QWidget {
    Q_OBJECT
public:
    explicit PanelLayout(QWidget* parent = nullptr);
    void set_single(bool single);
    bool single() const { return kind_ == 0; }
    // 0 single, 1 two side by side, 2 two stacked, 3 three, 4 four, 5 one above two.
    void set_layout(int kind, int top_share = 50, int left_share = 50);
    void set_editor_layout(int kind, const QStringList& types, int top_share = 50, int left_share = 50);
    int layout_kind() const { return kind_; }
    QString state_json() const;
    void restore_json(const QString& json);
    // The view under the cursor, else the last one used.
    ViewportWidget* active() const;
    ModelPanel* panel_at(QPoint global) const;
    QList<ViewportWidget*> views() const;
    // Single view of the panel under the cursor, or back to four (space tap).
    void toggle();
    void redraw_all();
    void set_all(const QString& key, const QString& json);
signals:
    void rightClick(QPoint global, int mods);
protected:
    bool event(QEvent*) override;
    bool eventFilter(QObject*, QEvent*) override;
private:
    void relayout();
    void position_dividers();
    QList<ModelPanel*> panels_;
    QGridLayout* grid_;
    QWidget* row_divider_ = nullptr;
    QWidget* column_divider_ = nullptr;
    int divider_offset_ = 0;
    int kind_ = 0;
    int last_multi_ = 4;
    int last_multi_focus_ = 1;
    int focus_ = 0;
    int top_share_ = 50;
    int left_share_ = 50;
    QString layout_before_single_;
    mutable ViewportWidget* last_ = nullptr;
};

} // namespace az
