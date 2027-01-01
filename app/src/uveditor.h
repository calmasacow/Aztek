// The UV Editor: the selected meshes' UVs in 0-1 space, picked and moved by UV, shell, edge or face, with the reference's
// projection, unfold, layout, cut and sew tools.
#pragma once
#include <QHash>
#include <QStringList>
class QAbstractButton;
class QComboBox;
class QToolButton;
class QDoubleSpinBox;
class QSlider;
class QCheckBox;
#include <QImage>
#include <QJsonArray>
#include <array>
#include <functional>
#include <QJsonObject>
#include <QPointF>
#include <QPolygonF>
#include <QSet>
#include <QVector>
#include <QToolBar>
#include <QToolButton>
#include <QWidget>

class QMenuBar;
class QAction;

namespace az {

class UvCanvas;

// The distinct option action of a UV Editor menu item, when it has one (uvtoolkit.cpp).
std::function<void()> uv_menu_option_action(QAction* action);
// Logs the Script Editor warning for a UV Editor control whose Shift-left click has no options window (uvtoolkit.cpp).
void uv_warn_no_options(const QString& label);
// Measure Pixel Distance for the UV marking menu, shared with the Image menu (uvtoolkit.cpp).
void uv_measure_pixel_distance(UvCanvas* canvas);

struct UvMesh {
    QString path;
    QVector<QPointF> maps;
    QVector<int> map_point;
    struct Face {
        int id = 0, shell = 0;
        QVector<int> maps, edges;
        // Its area on the surface, for UV Distortion.
        double area3d = 0;
        // Pin weight per face corner, for the canvas gradient.
        QVector<double> pin;
    };
    QVector<Face> faces;
    // Pin weight per UV map.
    QVector<double> pins;
    // map a, map b, edge
    QVector<std::array<int, 3>> borders;
    QSet<int> sel_faces, sel_edges, sel_points;
};

class UvCanvas : public QWidget {
    Q_OBJECT
public:
    explicit UvCanvas(QWidget* parent = nullptr);
    // The editor's menu bar, whose menus the right button's marking menu lists below its compass (#113).
    QMenuBar* menus = nullptr;
    void set_data(const QJsonObject& d);
    void set_mode(const QString& m);
    QString mode() const { return mode_; }
    void set_tool(const QString& t);
    QString tool() const { return tool_; }
    void frame(bool selected);
    // Reads the UV soft-selection settings and weights from the host (for the heat map and the B guide).
    void refresh_soft();
    // The UVs to act on, as polyEditUV arguments (pCube1.map[...]); falls back to the scene selection.
    QJsonArray targets() const;
    // The meshes shown, by path; the middle of what is selected (x below -1e8 when nothing is).
    QStringList mesh_paths() const;
    QPointF selection_center() const;
    // The selected UVs' bounds (empty when none).
    QRectF selection_bounds() const;
    // Whether any UV is selected; a one-point selection has null bounds but is still a valid selection.
    bool has_selection() const;
    // The active selection's center, or all shown UVs' center in object mode.
    QPointF display_center() const;
    // Pin state for the toolkit/menus: is anything selected, any/all selected pinned, any pin on the shown meshes.
    void pin_stats(bool& has_selection, bool& any_selected_pinned, bool& all_selected_pinned, bool& any_pinned) const;
    // Pin Tool's brush size in pixels and strength 0..1.
    double brush_radius_px() const { return brush_px_; }
    double brush_strength() const { return brush_strength_; }
    void set_brush_radius_px(double px) { brush_px_ = qBound(4.0, px, 600.0); }
    void set_brush_strength(double s) { brush_strength_ = qBound(0.0, s, 1.0); }
    // Edit Pivot: a click in the editor puts the pivot the Transform section turns and scales about.
    bool editing_pivot = false;
    bool has_pivot = false;
    QPointF pivot_uv;
    // The single pivot source of truth: the manual pivot when set, otherwise the selection or UV-area preset.
    QPointF pivot() const;
    void set_pivot(QPointF uv);
    void set_editing_pivot(bool on);
    int pivot_preset() const { return pivot_preset_; }
    void set_pivot_preset(int preset);
    bool pivot_use_uv_area() const { return pivot_use_uv_area_; }
    void set_pivot_use_uv_area(bool on);
    QRectF pivot_area() const { return pivot_area_; }
    void set_pivot_area(const QRectF& area);
    void reset_pivot();
    // Every UV of the meshes shown selected, or with invert those not selected now.
    void select_all_uvs(bool invert);
    // Select > Clear: drops the local UV selection, the edited pivot and the scene selection.
    void clear_uv_selection();
    // Cut/Sew > Split: separates the selected UVs along the edges around them.
    void split_selected();
    bool show_checker = false;
    // The material's image behind the UVs; what Image > Display Image turns off.
    bool show_image = true;
    void set_image(const QString& path, QPointF repeat, QPointF offset);
    // The UVs picked here become the scene's UV selection, which the views share, as the reference's do.
    void share_uv_selection();
    // Takes the scene's selection type without setting it back.
    void follow_mode(const QString& m);
    bool shaded = false;
    // View and Image menu switches.
    bool show_distortion = false, show_shell_borders = false, show_texture_borders = true, show_grid = true;
    // View > Heads-Up Display: the statistics and UV position readouts at the top left.
    bool show_uv_stats = true, show_uv_position = true;
    bool dim_image = false, image_unfiltered = false, image_ratio = false, pixel_snap = false;
    // 0 RGB, 1 RGBA, 2 Alpha.
    int image_channels = 0;
    // Image Range: the part of the image shown, 0 to 1 of its values.
    double image_lo = 0.0, image_hi = 1.0;
    // The image's exposure (stops), gamma and how strongly it shows (Dim's slider).
    double image_exposure = 0.0, image_gamma = 1.0, image_opacity = 1.0;
    QSize image_size() const { return image_.size(); }
    // Frame and zoom history: Undo View Change and Redo View Change.
    void undo_view(bool redo);
signals:
    void picked();
    void softSelectionChanged();
    void nudgeRequested(int dx, int dy);
    void symmetrizeRequested();
    void snapTogetherRequested(bool b_to_a);
    void stitchTogetherRequested(bool b_to_a);
    void stepSnapPressRequested();
    void stepSnapReleaseRequested();
    void editingPivotChanged(bool on);
    void pivotChanged();
    void pinOptionsRequested();
    void pinToolSettingsRequested();
    void toolChanged();
protected:
    void paintEvent(QPaintEvent*) override;
    void mousePressEvent(QMouseEvent*) override;
    void mouseMoveEvent(QMouseEvent*) override;
    void mouseReleaseEvent(QMouseEvent*) override;
    void wheelEvent(QWheelEvent*) override;
    void keyPressEvent(QKeyEvent*) override;
    void keyReleaseEvent(QKeyEvent*) override;
    void mouseDoubleClickEvent(QMouseEvent*) override;
    void contextMenuEvent(QContextMenuEvent*) override;
    void focusOutEvent(QFocusEvent*) override;
    void leaveEvent(QEvent*) override;
    void mode_menu(QPoint global, Qt::KeyboardModifiers mods = Qt::NoModifier);
private:
    QImage image_;
    struct ViewState {
        QPointF center;
        double scale;
    };
    QVector<ViewState> view_back_, view_ahead_;
    qint64 last_view_push_ = 0;
    void remember_view();
    QString image_path_;
    QPointF image_repeat_{1, 1}, image_offset_{0, 0};
    QPointF to_screen(QPointF uv) const;
    QPointF to_uv(QPointF p) const;
    double grid_step() const { return scale_ > 150 ? 0.1 : 1.0; }
    QPointF snap_pivot(QPointF pos) const;
    bool pivot_drag_ = false;
    int pivot_preset_ = 4;
    bool pivot_use_uv_area_ = false;
    QRectF pivot_area_{0.0, 0.0, 1.0, 1.0};
    bool x_held_ = false, v_held_ = false, j_held_ = false;
    QPointF drag_anchor_uv_;
    bool drag_anchor_valid_ = false;
    bool move_snap_on_ = false;
    double move_snap_value_ = 0.0;
    bool rotate_snap_on_ = false;
    double rotate_snap_value_ = 0.0;
    bool scale_snap_on_ = false;
    double scale_snap_value_ = 0.0;
    QPointF pivot_at_press_;
    // Selected maps per mesh, from the local UV selection or the scene's components.
    QHash<int, QSet<int>> active_maps() const;
    // Signature of the selection a manual pivot belongs to; a change drops a stale manual pivot.
    QString selection_key() const;
    void sync_pivot_to_selection();
    QString pivot_sel_key_;
    void pick(QPointF pos, QPointF to, bool rect, Qt::KeyboardModifiers mods);
    void cancel_canvas_manipulator();
    void tool_press(QMouseEvent* e);
    void pick_lasso(Qt::KeyboardModifiers mods);
    void pick_path(QPointF pos);
    void drag_to(QPointF pos, bool final);
    int handle_at(QPointF pos) const;

    QVector<UvMesh> meshes_;
    // The scene's selection type it follows: object until the scene goes to components (#99).
    QString mode_ = "object";
    QString tool_ = "move";
    // Local UV selection: mesh index -> maps.
    QHash<QString, QSet<int>> uv_sel_;
    // The last two edges or faces clicked, for Shift+double-click's path: mesh, "edge" or "face", id.
    struct Pick {
        QString mesh, kind;
        int id = -1;
    };
    QList<Pick> pick_hist_;
    // View: uv at the canvas centre and pixels per uv unit.
    QPointF center_{0.5, 0.5};
    double scale_ = 400;
    bool framed_ = false;
    enum class Mode { None, Pan, Zoom, Marquee, Drag, Lasso, Brush, BrushSize, SoftSize, Lattice } drag_ = Mode::None;
    // The UV Lattice Tool: its box, its points (row by row from the bottom), the one dragged.
    QRectF lat_box_;
    QVector<QPointF> lat_pts_;
    int lat_n_ = 3, lat_drag_ = -1;
    void lattice_reset();
    void lattice_apply(bool final);
    // UV brushes (Tools > Brushes): the stroke so far as u v du dv per step, the brush's size in pixels, B held.
    QJsonArray stroke_;
    double brush_px_ = 40;
    bool b_held_ = false;
    QPointF hover_{-1e18, -1e18};
    bool is_brush() const { return tool_.startsWith("brush:"); }
    // Pin Tool held with Ctrl/Alt erases pins under the brush.
    bool pin_erase_ = false;
    double brush_strength_ = 1.0;
    void brush_apply(bool final);
    // UV soft selection: shared on/off, curve and falloff mode with the viewport, UV-space radius and weights for the
    // canvas heat map. B held shows the radius guide and dragging sizes that UV radius.
    bool soft_enabled_ = false;
    double soft_radius_ = 0.5;
    QString soft_mode_ = "volume";
    bool soft_false_color_ = true;
    QString soft_color_curve_;
    QHash<QString, QVector<float>> soft_weights_;
    bool b_dragged_ = false;
    QPointF soft_drag_start_;
    double soft_drag_start_radius_ = 0.5;
    bool soft_b_ctx_ = false;
    QPolygonF lasso_;
    // The path tool's last pick: mesh and map.
    QString path_mesh_;
    int path_map_ = -1;
    QPointF press_, last_;
    QPointF pivot_;
    int handle_ = 0;
    bool applied_ = false;
    QJsonArray drag_targets_;
};

class UvEditor : public QWidget {
    Q_OBJECT
public:
    explicit UvEditor(QWidget* parent = nullptr);
    ~UvEditor() override;
    void refresh();
    // The tool, from the texture contexts; every UV Editor follows it.
    static void set_tool_everywhere(const QString& t);
    // What textureWindow's flags ask for.
    void apply_flags(const QJsonObject& props);
    // J hold-to-snap: step snapping for this editor's contexts only, with prior states restored on release.
    void set_step_snap_hold(bool on);
    bool step_snap_held() const { return step_snap_held_; }
private:
    void run(const QString& cmd, const QJsonObject& call = QJsonObject(), bool on_selection = true);
    // The UV Toolkit side panel (uvtoolkit.cpp, #108).
    QWidget* build_toolkit();
    // The menu bar over it all, as the reference's UV Editor has (uvtoolkit.cpp).
    QWidget* build_menu_bar();
    // Snap Together on the two UVs picked: the second's shell onto the first, or the other way.
    void snap_together(bool b_to_a);
    // Stitch Together: texMultiStitch on the open UV edges, A to B or B to A.
    void stitch_together(bool b_to_a);
    void assign_checker();
    void run_mapping_name(const QString& name);
    void open_mapping_options(const QString& kind);
    void open_layout_options();
    void open_unfold_options();
    // Shift-left click: opens a button's registered options window, or warns when it has none.
    void set_button_option(QAbstractButton* button, std::function<void()> option);
    bool eventFilter(QObject* watched, QEvent* event) override;
    QHash<QAbstractButton*, std::function<void()>> button_options_;
    QSet<QAbstractButton*> shift_pressed_;
    void symmetrize();
    QWidget* toolkit_ = nullptr;
    UvCanvas* canvas_ = nullptr;
    QHash<QString, QAction*> mode_buttons_;
    void show_tool(const QString& t);
    void sync_ui();
    void sync_toolkit_controls();
    std::function<void()> soft_curve_reload_;
    void reset_ui();
    // Pinning option boxes / tool settings.
    void show_pin_options();
    void show_pin_tool_settings();
    void sync_pin_controls();
    bool step_snap_held_ = false;
    bool tex_move_snap_before_ = false, tex_rotate_snap_before_ = false, tex_scale_snap_before_ = false;
    void refresh_uv_sets_list();
    // Toolbar, menu and toolkit controls kept in sync with the canvas.
    QAction* wireframe_act_ = nullptr;
    QAction* shaded_act_ = nullptr;
    QAction* distortion_act_ = nullptr;
    QAction* shell_borders_act_ = nullptr;
    QAction* texture_borders_act_ = nullptr;
    QAction* grid_act_ = nullptr;
    QAction* display_image_act_ = nullptr;
    QAction* checker_act_ = nullptr;
    QAction* dim_act_ = nullptr;
    QAction* unfiltered_act_ = nullptr;
    QAction* image_ratio_act_ = nullptr;
    QAction* pixel_snap_act_ = nullptr;
    QAction* bake_act_ = nullptr;
    QAction* toolbar_act_ = nullptr;
    QToolButton* channel_button_ = nullptr;
    QVector<QAction*> channel_actions_;
    QToolButton* pipeline_button_ = nullptr;
    QSlider* dim_slider_ = nullptr;
    QDoubleSpinBox* exposure_field_ = nullptr;
    QDoubleSpinBox* gamma_field_ = nullptr;
    QComboBox* view_transform_ = nullptr;
    QMenuBar* menu_bar_ = nullptr;
};

} // namespace az
