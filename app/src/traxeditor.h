// The Trax Editor: a character's scheduled clips over time, with their source and timeline ranges, moved, trimmed and
// time-scaled over the existing character/clip/clipSchedule commands.
#pragma once
#include <QJsonArray>
#include <QSet>
#include <QVector>
#include <QWidget>

class QMenu;
class QMenuBar;

namespace az {

struct TraxClip {
    QString name, source;
    int index = 0, track = 0;
    double start = 1, end = 2, sourceStart = 1, sourceEnd = 2;
    double scale = 1, weight = 1, preCycle = 0, postCycle = 1;
    bool enabled = true, mute = false, solo = false, lock = false, relative = false;
    // The group the clip is shown under, and its place among the character's groups.
    QString groupName;
    int groupIndex = -1;
    QJsonArray blends;
};

struct TraxCharacter {
    QString name, path;
    bool current = false;
    QVector<TraxClip> clips;
    QStringList sources;
};

struct TraxSound {
    QString name, file;
    double start = 0, end = 0, offset = 0, sourceStart = 0, sourceEnd = 0, total = 0;
    int track = 0;
    bool mute = false;
};

// The clip a menu action works on: the first of the selection.
struct TraxPick {
    bool ok = false;
    QString path;
    TraxClip clip;
};

class TraxCanvas : public QWidget {
    Q_OBJECT
public:
    explicit TraxCanvas(QWidget* parent = nullptr);
    void set_data(const QVector<TraxCharacter>& chars, const QVector<TraxSound>& sounds, double time, double fps);
    void frame_all();
    void frame_range(double a, double b);
    void center_time(double t);
    void select_clip(const QString& name);
    void highlight_clip(const QString& name);
    void deselect_all();
    void set_row_height(int h);
    void set_snap_time(bool on) { snap_time_ = on; }
    void delete_selected();
    void trim_selected(bool before);
    TraxPick pick() const;
    QVector<QPair<int, int>> selection() const;
    QString current_character() const;
    QStringList current_sources() const;
    const QVector<TraxCharacter>& characters() const { return chars_; }
    const TraxCharacter* character_at(int ci) const;
    const TraxClip* clip_at_index(int ci, int ki) const;
    void select_all();
    double time() const { return time_; }
    double view_t0() const { return t0_; }
    double view_tpp() const { return tpp_; }
    int left_margin() const { return left_w_; }
    double time_at(double x) const { return frame_at(x); }
    QString selected_sound_name() const;
    bool selected_sound_muted() const;
    void toggle_sound_mute();
    QSize sizeHint() const override;
signals:
    void edited();
    void contextMenuRequested(QPoint global);
    void viewChanged();
protected:
    void paintEvent(QPaintEvent*) override;
    void mousePressEvent(QMouseEvent*) override;
    void mouseMoveEvent(QMouseEvent*) override;
    void mouseReleaseEvent(QMouseEvent*) override;
    void wheelEvent(QWheelEvent*) override;
    void keyPressEvent(QKeyEvent*) override;
    void resizeEvent(QResizeEvent*) override;
private:
    // A group of clips: its name, its place and how many tracks its clips use.
    struct TraxGroup {
        QString name;
        int index = 0;
        // The lowest track its clips use: the group's rows start there.
        int first = 0;
        int tracks = 0;
    };
    QVector<TraxGroup> groups_of(int ci) const;
    int group_header_top(int ci, const QString& name) const;
    int group_track_top(int ci, const QString& name, int track) const;
    bool group_collapsed(int ci, const QString& name) const { return collapsed_groups_.contains({ci, name}); }
    int tracks_of(int ci) const;
    bool collapsed(int ci) const { return collapsed_.contains(ci); }
    int character_height(int ci) const;
    int header_top(int ci) const;
    int track_top(int ci, int track) const;
    int soundtrack_top() const;
    int max_sound_track() const;
    int soundtrack_tracks() const;
    double x_of(double frame) const;
    double frame_at(double x) const;
    QRectF clip_rect(int ci, const TraxClip& k) const;
    QPair<int, int> clip_at(QPointF p) const;
    QRectF sound_rect(int index, const TraxSound& s) const;
    int sound_at(QPointF p) const;
    TraxSound preview_sound(int index) const;
    int sound_corner_at(int index, QPointF p) const;
    void apply_sound_edit();
    // Which corner number a point grabs: 0 the body, 1 source start, 2 source end, 3 timeline start, 4 timeline end.
    int corner_at(int ci, int ki, QPointF p) const;
    TraxClip preview(int ci, int ki) const;
    // The largest requested track move that keeps every selected clip on a free stretch of track.
    int track_delta(int requested) const;
    bool track_free(int ci, int ki, int track, double df) const;
    void apply_edit();
    void sync_selection();
    // The box around a multiple selection: its bounds, and the center dot (1) and side triangles (2 left, 3 right).
    bool selection_box(QRectF& box) const;
    int selection_handle(QPointF p, QRectF& box) const;
    // The marquee: every clip the rectangle touches, added to the selection or replacing it.
    void select_in_rect(QRectF r, bool add);
    bool blended(const TraxClip& a, const TraxClip& b) const;
    bool collides(int ci, int ki, double start, double end, int track) const;
    bool move_valid(double df, int dtrack) const;
    bool scale_valid(double factor, double pivot) const;
    void set_track_flag(int ci, int track, const QString& group, const QString& flag, bool on);
    void solo_track(int ci, int track, const QString& group);
    void mute_track(int ci, int track, const QString& group);
    void move_track(int ci, int track, const QString& group, int dir);
    QVector<TraxCharacter> chars_;
    QVector<TraxSound> sounds_;
    QSet<QPair<int, int>> sel_;
    int sel_sound_ = -1;
    QSet<int> collapsed_;
    QSet<QPair<int, QString>> collapsed_groups_;
    bool snap_time_ = true;
    double time_ = 1, fps_ = 24, t0_ = 0, tpp_ = 2;
    int row_h_ = 26, header_h_ = 18, left_w_ = 110;
    bool framed_ = false;
    enum class Mode { None, Move, SourceStart, SourceEnd, TimelineStart, TimelineEnd, GroupScale, Marquee, Scrub, Pan };
    Mode mode_ = Mode::None;
    QPair<int, int> grabbed_{-1, -1};
    int grabbed_sound_ = -1;
    QPointF press_, last_;
    double drag_frames_ = 0;
    int drag_tracks_ = 0;
    double scale_pivot_ = 0, scale_origin_ = 0, scale_factor_ = 1;
    QRectF marquee_;
    bool marquee_add_ = false;
};

// The frame ruler under the tracks, in a strip of its own.
class TraxRuler : public QWidget {
    Q_OBJECT
public:
    explicit TraxRuler(TraxCanvas* canvas, QWidget* parent = nullptr);
    QSize sizeHint() const override;
protected:
    void paintEvent(QPaintEvent*) override;
    void mousePressEvent(QMouseEvent*) override;
    void mouseMoveEvent(QMouseEvent*) override;
private:
    void scrub(QPointF p);
    TraxCanvas* canvas_;
};

class TraxEditor : public QWidget {
    Q_OBJECT
public:
    explicit TraxEditor(QWidget* parent = nullptr);
    void refresh();
    // A UI request from clipEditor: TraxFrameAll, TraxFrameRange|a|b, TraxSelectClip|name, TraxHighlightClip|name,
    // TraxDeselectAll, TraxSelectBlend|i|j.
    void handle(const QString& name, const QString& payload);
signals:
    void open_editor(const QString& which);
private:
    void build_menus(QMenuBar* mb);
    void add_clip_actions(QMenu* m);
    void add_view_actions(QMenu* m);
    void add_create_actions(QMenu* m);
    void add_library_actions(QMenu* m);
    void add_list_actions(QMenu* m);
    void blend_selected();
    void match_selected();
    void create_animation_clip();
    void load_selected_characters();
    void after_edit();
    TraxCanvas* canvas_ = nullptr;
};

} // namespace az
