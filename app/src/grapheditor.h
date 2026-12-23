// The Graph Editor: the selection's animation curves, their keys and tangents, edited as in the reference.
#pragma once
#include <array>
#include <functional>
#include <QColor>
#include <QHash>
#include <QJsonArray>
#include <QJsonObject>
#include <QList>
#include <QPointF>
#include <QSet>
#include <QString>
#include <QStringList>
#include <QVector>
#include <QWidget>

class QTreeWidget;
class QToolBar;
class QLineEdit;
class QVBoxLayout;
class QAction;
class QMenu;

namespace az {

struct CurveView {
    QString curve, channel, node;
    int component = -1;
    QColor color;
    QVector<QPointF> samples;
    // time, value, in slope, out slope
    QVector<std::array<double, 4>> keys;
    // Handle lengths in frames and value: in x, in y, out x, out y. Drawn on weighted curves.
    QVector<std::array<double, 4>> handles;
    bool weighted = false;
    QVector<QPointF> buffer;
    QStringList itt, ott;
    bool visible = true;
    // The channel row behind the curve, and what the outliner needs to edit and draw it.
    QString plug, attrName, curveType;
    bool locked = false, muted = false, keyable = true, userDefined = false, hidden = false, drivenKey = false;
    bool clipCurve = false;
    QVector<bool> tanLock, weightLock;
};

enum class CurveDisplay { Absolute, Stacked, Normalized };

class CurveCanvas : public QWidget {
    Q_OBJECT
public:
    explicit CurveCanvas(QWidget* parent = nullptr);
    void set_curves(const QVector<CurveView>& c, double time);
    void frame(bool selected_only);
    void frame_time(bool selected_only);
    void frame_playback_range(double lo, double hi);
    void center_time(double t);
    QList<QPair<QString, int>> selected_keys() const;
    QList<QPair<QString, int>> editable_selected_keys() const;
    bool curve_is_locked(const QString& curve) const;
    void select_all_keys_of(const QSet<QString>& curves);
    void select_unsnapped();
    void clear_key_selection();
    void clear_selection();
    void delete_keys_matching(const std::function<bool(const QString&, double)>& pred);
    QVector<CurveView>& curves() { return curves_; }
    void set_display(CurveDisplay d);
    void renormalize();
    void refresh_maps();
    bool prune_hidden_selection();
    double time() const { return time_; }
    QSet<QString> selected_curve_names() const { return sel_curves_; }
    void set_active_curves(const QSet<QString>& names);
    // What a left drag does here, as the key contexts set it: select, move, scale, set, insert, dolly, track or time.
    static void set_tool(const QString& t);
    static QString tool();
    // The selected keys as frames, curve by curve.
    QList<QPair<QString, double>> selected_times() const;
    // Keeps a selection across a command that moves keys, by naming where the picked keys end up.
    void begin_pending_selection(const QVector<QPair<QString, double>>& times);
    void end_pending_selection();
    // Frames to sample curves over, and the step.
    std::array<double, 3> sample_window() const;

    // View and display options, matching the reference's View and Select menus and toolbar.
    void set_show_buffer_curves(bool on);
    void set_show_play_range_shades(bool on);
    void set_lock_play_range_shades(bool on);
    void set_highlight_affected_curves(bool on);
    void set_show_infinity(bool on);
    void set_key_display(int mode);       // 0 Always, 1 Never, 2 Active Only
    void set_tangent_display(int mode);   // 0 Always, 1 Never, 2 On Active Keys
    void set_curve_name_display(int mode); // 0 Always, 1 Never, 2 Active Only
    void set_simple_key_view(bool on);
    void set_ruler_top(bool on);
    void set_theme(int theme);            // 0 dark, 1 light, 2 TRS distinct, 3 colorblind, 4 classic
    void set_selection_mask(bool curve, bool key, bool in_tan, bool out_tan);
    void set_pre_select_highlight(bool on);
    void set_prefer_selected_curves(bool on);
    void set_snap_time_to_selection(bool on);
    void set_time_snap(bool on);
    void set_value_snap(bool on);
    void set_drag_constraint(int mode);   // 0 none, 1 x, 2 y
    void set_play_range(double lo, double hi);

    bool can_undo_view() const { return !view_undo_.isEmpty(); }
    bool can_redo_view() const { return !view_redo_.isEmpty(); }
    bool undo_view(bool redo);

signals:
    void markingMenuRequested(QPoint global);
    void keysChanged();
    void selectionChanged();
    void timeDragged(double t);
protected:
    void paintEvent(QPaintEvent*) override;
    void mousePressEvent(QMouseEvent*) override;
    void mouseMoveEvent(QMouseEvent*) override;
    void mouseReleaseEvent(QMouseEvent*) override;
    void wheelEvent(QWheelEvent*) override;
    void keyPressEvent(QKeyEvent*) override;
    void keyReleaseEvent(QKeyEvent*) override;
    void focusOutEvent(QFocusEvent*) override;
    void resizeEvent(QResizeEvent*) override;
private:
    bool marking_held_ = false;
    struct ViewState {
        double t0, v0, tpp, vpp;
    };
    double plot_top() const;
    double plot_bottom() const;
    QPointF to_screen(double t, double v) const;
    QPointF to_graph(QPointF p) const;
    // A curve's point on screen, through the stacked or normalized view.
    QPointF curve_point(int ci, double t, double v) const;
    void update_maps();
    void frame_impl(bool selected_only, bool record);
    void push_view(const ViewState& old);
    ViewState view_state() const { return {t0_, v0_, tpp_, vpp_}; }
    bool apply_view_state(const ViewState& s) { t0_ = s.t0; v0_ = s.v0; tpp_ = s.tpp; vpp_ = s.vpp; update(); return true; }
    void nudge_keys(double frames);
    void retime_keys(double factor);
    QPair<int, int> key_at(QPointF p) const;
    int curve_at(QPointF p) const;
    void apply_drag(QPointF to, bool final);
    // A selected key's tangent handle on screen: side -1 in, 1 out.
    QPointF handle_point(int ci, int ki, int side) const;
    // The handle of a selected key under p: (curve, key, side), or curve -1.
    std::array<int, 3> handle_at(QPointF p) const;
    void apply_handle(QPointF to, bool final);
    bool curve_active(int ci) const;
    QColor bg_color() const;
    QColor ruler_color() const;
    QColor grid_color() const;
    QColor text_color() const;
    QColor curve_color_for(const CurveView& c) const;

    QVector<CurveView> curves_;
    QSet<QPair<int, int>> sel_;
    QSet<QString> sel_curves_, active_curves_;
    double time_ = 1;
    // View: graph point at the canvas origin and units per pixel.
    double t0_ = -2, v0_ = 12, tpp_ = 0.2, vpp_ = 0.05;
    enum class Mode { None, Pan, Zoom, Marquee, Move, Scrub, Handle } mode_ = Mode::None;
    // The tangent handle being dragged: curve, key, side; and its direction when the drag began, for Shift.
    std::array<int, 3> handle_{-1, -1, 0};
    QPointF handle_dir_;
    QPointF press_, last_;
    QPointF drag_delta_;
    bool drag_applied_ = false;
    int axis_lock_ = 0;
    bool framed_ = false;
    CurveDisplay display_ = CurveDisplay::Absolute;
    // Per curve: value * first + second is what the view shows.
    QVector<QPair<double, double>> maps_;
    // View options.
    bool show_buffer_ = false, show_play_shades_ = true, lock_play_shades_ = false;
    bool highlight_affected_ = false, show_infinity_ = true;
    int key_display_ = 0, tangent_display_ = 2, curve_name_display_ = 1;
    bool simple_key_view_ = false, ruler_top_ = true;
    int theme_ = 0;
    bool sel_curve_ = true, sel_key_ = true, sel_in_tan_ = true, sel_out_tan_ = true;
    bool pre_select_ = false, prefer_selected_ = false, snap_time_to_sel_ = false;
    bool time_snap_ = true, value_snap_ = false;
    int drag_constraint_ = 0;
    double play_min_ = 0, play_max_ = 0;
    QPair<int, int> hover_key_{-1, -1};
    int hover_curve_ = -1;
    QVector<ViewState> view_undo_, view_redo_;
    ViewState drag_view_{};
    bool drag_view_valid_ = false;
    bool view_touched_ = false;
    int framed_width_ = 0;
    bool pending_sel_active_ = false;
    QVector<QPair<QString, double>> pending_sel_times_;
    QVector<QPair<QString, double>> drag_sel_times_;
    QList<QPair<QString, int>> drag_key_indices_;
    double drag_anchor_t_ = 0, drag_anchor_v_ = 0;
    bool drag_anchor_valid_ = false;
};

class ChannelPanel;
class GraphSplitContainer;
class GraphEditor : public QWidget {
    Q_OBJECT
    Q_PROPERTY(QStringList selectedCurves READ selectedCurves)
public:
    explicit GraphEditor(QWidget* parent = nullptr);
    void refresh();
    QStringList selectedCurves() const;
protected:
    void showEvent(QShowEvent*) override;
private:
    void build_menus(QVBoxLayout* v);
    void build_toolbar(QVBoxLayout* v);
    void set_tangents(const QString& in, const QString& out);
    void set_tangents_side(bool out_only, const QString& type);
    // The curves of the selected keys, or of the tree's selection.
    QJsonArray target_curves() const;
    QSet<QString> target_curve_set() const;
    // The canvas's picked keys become the scene's key selection, for commands taking -sl.
    bool sync_selection();
    void isolate(bool on);
    void update_visibility();
    void update_toolbar_state();
    void update_stats();
    void refresh_playback_range();
    void apply_theme(int theme);
    void set_view_mode(CurveDisplay d);
    QStringList scene_selection_names() const;
    void delete_keys_in_view(const std::function<bool(const CurveView&, int)>& pred);
    void add_inbetween(int dir);
    void lock_selected(bool lock);
    void mute_selected(bool mute);
    void pin_selected(bool pin);
    void set_infinity_targets(const QString& which, const QString& value);
    void filter_targets(const QString& filter, QJsonObject extra = {});
    QVector<CurveView> curves_from_json(const QJsonObject& r, QStringList* key_list = nullptr) const;

    ChannelPanel* panel_ = nullptr;
    CurveCanvas* canvas_ = nullptr;
    GraphSplitContainer* split_ = nullptr;
    QToolBar* tool_bar_ = nullptr;
    QLineEdit *stats_t_ = nullptr, *stats_v_ = nullptr;
    QString tree_key_;
    QSet<QString> pinned_;
    bool show_layer_weight_ = true;
    bool auto_load_ = true;
    bool splitter_initialized_ = false;
    bool load_armed_ = false;
    bool merge_load_ = false;
    QStringList loaded_nodes_;
    QSet<QString> auto_expanded_shapes_;
    bool suppress_scene_refresh_ = false;
    bool in_clip_mode_ = false;
    QString clip_selection_key_;
    QSet<QString> pre_clip_selection_;
    QStringList recent_searches_;
    QStringList bookmarked_objects_;
    QList<QPair<QString, QString>> bookmarked_curves_;
    QStringList override_nodes_;
    bool bookmark_override_ = false;
    QStringList last_scene_selection_;
    // View options.
    bool auto_frame_ = true, auto_frame_time_ = false;
    bool show_buffer_ = false, show_play_shades_ = true, lock_play_shades_ = false;
    bool highlight_affected_ = false, show_infinity_ = true, show_pins_ = true;
    bool simple_toolbar_ = false, isolate_ = false;
    bool ruler_top_ = true;
    int key_display_ = 0, tangent_display_ = 2, curve_name_display_ = 1;
    bool simple_key_view_ = false;
    int theme_ = 0;
    int drag_mode_ = 0;
    double play_min_ = 0, play_max_ = 100;
    int animated_shapes_ = 0; // 0 All, 1 One, 2 None
    CurveDisplay display_ = CurveDisplay::Absolute;
    // Filters and selection.
    QSet<QString> show_obj_filters_, show_attr_filters_;
    bool invert_shown_ = false;
    bool show_shapes_ = true;
    QHash<QString, QAction*> show_obj_actions_, show_attr_actions_;
    QAction* invert_shown_action_ = nullptr;
    QAction* show_shapes_action_ = nullptr;
    // Shared action state.
    QAction* tool_actions_[3] = {nullptr, nullptr, nullptr}; // move, insert, region
    QAction* display_actions_[3] = {nullptr, nullptr, nullptr};
    QAction* menu_display_actions_[3] = {nullptr, nullptr, nullptr};
    QAction* renormalize_action_ = nullptr;
    QHash<QString, QAction*> tangent_actions_;
    QAction* break_action_ = nullptr;
    QAction* unify_action_ = nullptr;
    QAction* free_action_ = nullptr;
    QAction* lock_action_ = nullptr;
    QAction* time_snap_action_ = nullptr;
    QAction* value_snap_action_ = nullptr;
    QAction* drag_constraint_action_ = nullptr;
    QAction* auto_load_action_ = nullptr;
    QAction* auto_load_menu_action_ = nullptr;
    QAction* load_selected_action_ = nullptr;
    QAction* add_selected_action_ = nullptr;
    QList<QAction*> simple_extra_actions_;
};

} // namespace az
