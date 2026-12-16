// The Dope Sheet: the selection's keys as rounded ticks over time, per scene/object/channel/channel set, and the
// Set Driven Key window's host.
#pragma once
#include <functional>
#include <QColor>
#include <QIcon>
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

class QAction;
class QActionGroup;
class QLineEdit;
class QMenu;
class QTimer;
class QMenuBar;
class QToolBar;
class QVBoxLayout;

namespace az {

class DopeSplitContainer;
QIcon dope_icon(const QString& kind, bool dim = false);

struct DopeKey {
    double t = 0;
    double v = 0;
    bool breakdown = false;
};

struct DopeRow {
    enum class Kind {
        SceneSummary,
        Summary,
        SummaryGroup,
        ChannelSetsHeader,
        ChannelSetRow,
        ChannelSetObject,
        ChannelSetChannel,
        ObjectSelectionHeader,
        ObjectRow,
        ChannelRow,
        ShapeRow
    };
    Kind kind = Kind::ChannelRow;
    // Unique key for outliner selection and hover.
    QString key;
    QString label;
    QString path;      // object path, shape path, curve name or channel-set id
    QString node;      // owning object/node
    QString plug;
    QString attrName;
    QStringList curves;
    QColor color;
    int depth = 0;
    int textX = 0;
    bool data = false;
    bool bold = false;
    bool italic = false;
    bool channel = false;
    bool locked = false;
    bool muted = false;
    bool hasAttrs = false;
    bool attrsExpanded = true;
    bool hasShapes = false;
    bool shapesExpanded = false;
};

struct DopeCurveData {
    QString curve, channel, shortChannel, plug, node, attrName, curveType;
    int component = -1;
    QVector<DopeKey> keys;
    bool locked = false;
    bool muted = false;
    // Set when the curve is a selected Trax clip's source curve: its clip name(s) and source.
    QString clipSource, clipCharacter;
    QStringList clipNames;
    int sourceMember = -1;
};
struct DopeObjectData {
    QString path, name, type;
    bool dag = true;
    QStringList shapeTypes, animatedShapes;
    QVector<DopeCurveData> curves;
    QHash<QString, QVector<DopeCurveData>> shapeCurves;
    QSet<QString> keyableAttrs, visibleAttrs, userDefinedAttrs;
    // Set when the object row comes from selected Trax clips: unique row id per clip source, and its clip name(s).
    QString rowId, clipSource, clipCharacter;
    QStringList clipNames;
};
struct DopeChannelSetData {
    QString id, name;
    QColor color;
    int colorIndex = 0;
    QSet<QString> curves;
};
enum class DopePart { None, Body, AttrToggle, ShapeToggle, Lock, Mute, SummaryToggle, HeaderToggle, Plus };

class DopeOutliner : public QWidget {
    Q_OBJECT
public:
    explicit DopeOutliner(QWidget* parent = nullptr);
    void set_rows(const QVector<DopeRow>& rows);
    void set_selected_rows(const QSet<QString>& keys);
    void set_active_curves(const QSet<QString>& curves);
    void set_show_mute_info(bool on);
    void set_hover_row(int row);
    void set_scroll(int y);
    int scroll() const { return scroll_; }
    int contentHeight() const;
    void edit_set_name(const QString& id);
signals:
    void rowClicked(int row, Qt::KeyboardModifiers mods, DopePart part);
    void rowsDragged(int originRow, int currentRow, Qt::KeyboardModifiers mods);
    void rowContextMenu(int row, const QPoint& globalPos);
    void emptyClicked();
    void plusClicked();
    void setRenamed(const QString& id, const QString& name);
    void setRenameRequested(const QString& id);
    void scrollChanged(int y);
protected:
    void paintEvent(QPaintEvent*) override;
    void mousePressEvent(QMouseEvent*) override;
    void mouseMoveEvent(QMouseEvent*) override;
    void mouseReleaseEvent(QMouseEvent*) override;
    void wheelEvent(QWheelEvent*) override;
    void leaveEvent(QEvent*) override;
    void contextMenuEvent(QContextMenuEvent*) override;
    void mouseDoubleClickEvent(QMouseEvent*) override;
    bool event(QEvent*) override;
    bool eventFilter(QObject*, QEvent*) override;
private:
    int row_at(int y) const;
    DopePart part_at(int row, const QPoint& pos, DopeRow* out = nullptr) const;
    QRectF row_rect(int row) const;
    QVector<DopeRow> rows_;
    QSet<QString> selected_, active_curves_;
    int scroll_ = 0;
    int hover_row_ = -1;
    bool show_mute_info_ = false;
    bool dragging_ = false;
    int drag_origin_ = -1;
    int drag_current_ = -1;
    Qt::KeyboardModifiers drag_mods_;
    double drag_y_ = 0;
    int drag_dir_ = 0;
    QTimer* drag_timer_ = nullptr;
    void update_drag_target();
    int section_start(int row) const;
    int section_end(int header) const;
    int clamp_drag_row(int raw_row, double y) const;
    QLineEdit* edit_ = nullptr;
    QString edit_id_;
    bool edit_cancel_ = false;
};

class DopeCanvas : public QWidget {
    Q_OBJECT
public:
    explicit DopeCanvas(QWidget* parent = nullptr);
    void set_data(const QVector<DopeRow>& rows, const QHash<QString, QVector<DopeKey>>& keys, double time);
    void set_locked_curves(const QSet<QString>& curves);
    void set_selected_keys(const QSet<QPair<QString, double>>& keys, bool emit_signal = true);
    void set_selected_rows(const QSet<QString>& rows);
    void set_scroll(int y);
    void set_show_key_values(bool on);
    void set_time_snap(bool on);
    void set_play_range(double lo, double hi);
    void frame_all();
    void frame_selection();
    void frame_playback_range();
    void center_current_time();
    void select_unsnapped();
    void select_all_keys();
    void clear_selection();
    QSet<QPair<QString, double>> selected_keys() const { return sel_; }
    // Selected keys as curve + frame pairs.
    QList<QPair<QString, double>> selected_times() const;
    // What a left drag does here, as the key contexts set it: select, move, scale, insert, set, dolly, track or time.
    static void set_tool(const QString& t);
    static QString tool();
signals:
    void edited();
    void selectionChanged();
    void timeDragged(double t);
    void hoverRowChanged(int row);
    void contextRequested(const QPoint& globalPos);
protected:
    void paintEvent(QPaintEvent*) override;
    void mousePressEvent(QMouseEvent*) override;
    void mouseMoveEvent(QMouseEvent*) override;
    void mouseReleaseEvent(QMouseEvent*) override;
    void wheelEvent(QWheelEvent*) override;
    void keyPressEvent(QKeyEvent*) override;
    void mouseDoubleClickEvent(QMouseEvent*) override;
    void leaveEvent(QEvent*) override;
    void contextMenuEvent(QContextMenuEvent*) override;
    bool eventFilter(QObject*, QEvent*) override;
private:
    double x_of(double t) const { return (t - t0_) / tpp_; }
    double t_of(double x) const { return t0_ + x * tpp_; }
    double row_top(int i) const { return kRulerH + i * kRowH - scroll_; }
    int row_at(double y) const;
    struct KeyHit { int row = -1; double t = 0; };
    KeyHit key_at(QPointF pos) const;
    QJsonArray selected_refs() const;
    QJsonArray editable_selected_refs() const;
    bool curve_is_locked(const QString& curve) const { return locked_curves_.contains(curve); }
    QStringList editable_row_curves(int row) const;
    bool place_key_edit(int row, double t);
    void reposition_key_edit();
    void begin_key_edit(int row, double t);
    void commit_key_edit();
    void cancel_key_edit();
    QVector<DopeRow> rows_;
    QHash<QString, QVector<DopeKey>> keys_;
    QSet<QString> locked_curves_;
    QSet<QPair<QString, double>> sel_;
    QSet<QPair<QString, double>> click_target_;
    bool collapse_click_ = false;
    QSet<QString> selected_rows_;
    double time_ = 1, t0_ = 0, tpp_ = 0.1;
    double play_min_ = 0, play_max_ = 100;
    int scroll_ = 0;
    static constexpr int kRulerH = 25;
    static constexpr int kRowH = 25;
    bool framed_ = false;
    bool show_key_values_ = true;
    bool time_snap_ = false;
    enum class Mode { None, Marquee, Move, Pan, Zoom, Scrub, Scale, Insert } mode_ = Mode::None;
    QPointF press_, last_;
    double drag_frames_ = 0;
    double scale_pivot_ = 0;
    double scale_factor_ = 1;
    double last_insert_t_ = 0;
    int hover_row_ = -1;
    QLineEdit* key_edit_ = nullptr;
    QString key_edit_row_key_;
    QString key_edit_curve_;
    double key_edit_t_ = 0;
    bool key_edit_cancel_ = false;
};

class DopeSheet : public QWidget {
    Q_OBJECT
public:
    explicit DopeSheet(QWidget* parent = nullptr);
    void refresh();
protected:
    void showEvent(QShowEvent*) override;
private:
    void build_menus(QVBoxLayout* v);
    void build_toolbar(QVBoxLayout* v);
    void rebuild_rows();
    void update_visibility();
    void update_fields();
    void update_toolbar_state();
    void refresh_playback_range();
    QJsonObject run_curves(const QString& range) const;
    QString channel_label(const DopeCurveData& c) const;
    QString object_label(const DopeObjectData& o) const;
    QString object_key(const DopeObjectData& o) const;
    QString clip_suffix(const DopeObjectData& o) const;
    bool clip_mode() const { return clip_mode_; }
    QVector<const DopeObjectData*> object_order() const;
    QVector<const DopeCurveData*> display_curves(const DopeObjectData& o) const;
    void begin_undo();
    void end_undo();
    void edit_cut(bool options);
    void edit_copy(bool options);
    void edit_paste(bool options);
    void edit_delete(bool options);
    void edit_snap(bool options);
    QSet<QString> selected_key_curves() const;
    QSet<QString> row_selected_curves() const;
    QSet<QString> target_curves() const;
    QList<QPair<QString, int>> selected_refs() const;
    bool sync_selection();
    void on_row_clicked(int row, Qt::KeyboardModifiers mods, DopePart part);
    void on_rows_dragged(int origin_row, int current_row, Qt::KeyboardModifiers mods);
    void on_row_context(int row, const QPoint& globalPos);
    int anchor_row() const;
    QSet<QString> row_run(int a, int b) const;
    void select_row_click(int row, Qt::KeyboardModifiers mods);
    void apply_row_selection_to_keys();
    void lock_selected(bool lock);
    void mute_selected(bool mute);
    void bake_selected(bool options = false);
    void offset_keys_dialog();
    void scale_keys_dialog();
    void show_search();
    void open_anim_spreadsheet();
    void show_canvas_context(const QPoint& globalPos);
    void build_transformation_tools(QMenu* menu);
    void build_view_menu(QMenu* menu);
    void build_channels_menu(QMenu* menu);
    void build_keys_menu(QMenu* menu);
    void build_show_contents(QMenu* show);
    QJsonArray target_plugs() const;
    QSet<QString> filtered_curves_all() const;
    bool object_matches_filters(const DopeObjectData& o) const;
    bool channel_matches_filters(const DopeObjectData& o, const DopeCurveData& c) const;
    void add_inbetween(int dir);
    void load_channel_sets();
    void create_channel_set(const QSet<QString>& curves);
    void delete_channel_set(const QString& id);
    void add_to_channel_set(const QString& id, const QSet<QString>& curves, bool add);
    void reset_channel_set_colors();
    void export_channel_sets(bool all);
    void import_channel_sets();
    QStringList channel_set_plugs(const QString& id) const;
    QStringList channel_set_names() const;
    void delete_keys_matching(const std::function<bool(const QString&, double)>& pred);
    void set_scene_key_selection();
    QString humanize_channel(const QString& ch) const;

    DopeOutliner* outliner_ = nullptr;
    DopeCanvas* canvas_ = nullptr;
    DopeSplitContainer* split_ = nullptr;
    QToolBar* tool_bar_ = nullptr;
    QLineEdit* frame_field_ = nullptr;
    QLineEdit* value_field_ = nullptr;
    QMenuBar* menu_bar_ = nullptr;

    struct ViewActions {
        QAction* show_key_values = nullptr;
        QAction* auto_frame = nullptr;
        QAction* scene_summary = nullptr;
        QAction* dope_summary = nullptr;
        QAction* channel_sets = nullptr;
        QAction* hierarchy_below = nullptr;
        QAction* auto_load = nullptr;
        QAction* load_selected = nullptr;
        QAction* add_selected = nullptr;
        QAction* invert_shown = nullptr;
        QAction* select_tool = nullptr;
        QAction* move_tool = nullptr;
        QAction* scale_tool = nullptr;
        QAction* insert_tool = nullptr;
        QAction* frame_all = nullptr;
        QAction* frame_playback = nullptr;
        QAction* center_time = nullptr;
        QAction* autoload_btn = nullptr;
        QAction* load_btn = nullptr;
        QAction* time_snap = nullptr;
    } act_;
    QHash<QString, QAction*> show_obj_actions_, show_attr_actions_;

    QVector<DopeObjectData> objects_;
    QVector<DopeRow> rows_;
    QHash<QString, QVector<DopeKey>> keys_;
    QVector<DopeChannelSetData> sets_;
    QSet<QString> selected_rows_;
    QString row_anchor_key_;
    bool shift_adds_range_ = false;
    QSet<QString> shift_range_base_;
    QSet<QString> selection_drag_base_;
    QStringList loaded_nodes_;
    QString search_text_;

    bool show_key_values_ = true;
    bool auto_frame_ = false;
    bool show_scene_summary_ = false;
    bool show_summary_ = true;
    bool show_channel_sets_ = true;
    bool hierarchy_below_ = false;
    bool auto_load_ = true;
    bool summary_expanded_ = false;
    bool channel_sets_expanded_ = true;
    bool object_section_expanded_ = true;
    bool show_shapes_ = true;
    bool show_dag_only_ = false;
    bool invert_shown_ = false;
    int animated_shapes_ = 0; // 0 All, 1 One, 2 None
    QSet<QString> show_obj_filters_, show_attr_filters_;
    QSet<QString> collapsed_attrs_, expanded_shapes_, collapsed_sets_, collapsed_summary_groups_;
    QSet<QString> hidden_curves_, hidden_objects_;
    QSet<QString> display_checks_;
    QHash<QString, int> display_radio_;
    double play_min_ = 0, play_max_ = 100;
    double time_ = 1;
    bool first_frame_ = true;
    bool syncing_selection_ = false;
    bool splitter_initialized_ = false;
    bool suppress_scene_refresh_ = false;
    bool clip_mode_ = false;
    int clip_selected_count_ = 0;
    QString clip_view_key_;
};

} // namespace az
