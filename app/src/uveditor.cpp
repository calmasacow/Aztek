#include "uveditor.h"
#include "uvoptions.h"
#include "widgets.h"
#include <QSplitter>
#include "aztek.h"
#include "host.h"
#include "icons.h"
#include "uv_icons.h"
#include "themes.h"
#include "markingmenu.h"
#include <QMenuBar>
#include <QPointer>
#include <QSettings>

#include <QAbstractButton>
#include <QAbstractItemView>
#include <QActionGroup>
#include <QApplication>
#include <QComboBox>
#include <QCheckBox>
#include <QContextMenuEvent>
#include <QDialog>
#include <QDialogButtonBox>
#include <QDoubleSpinBox>
#include <QFormLayout>
#include <QPushButton>
#include <QJsonArray>
#include <QKeyEvent>
#include <QLabel>
#include <QMenu>
#include <QMouseEvent>
#include <QPainter>
#include <QPainterPath>
#include <QTimer>
#include <QSlider>
#include <QDateTime>
#include <QFileDialog>
#include <QFileInfo>
#include <QFocusEvent>
#include <QFrame>
#include <QHBoxLayout>
#include <QLineEdit>
#include <QSignalBlocker>
#include <QToolBar>
#include <QVBoxLayout>
#include <QWheelEvent>
#include <algorithm>
#include <QFontMetricsF>
#include <cmath>

namespace az {

// The ids as runs, "4" or "6:9": one component name each (pSphere1.e[4] pSphere1.e[6:9]), as the reference writes them.
static QStringList id_runs(QList<int> ids) {
    std::sort(ids.begin(), ids.end());
    ids.erase(std::unique(ids.begin(), ids.end()), ids.end());
    QStringList parts;
    for (int i = 0; i < ids.size();) {
        int j = i;
        while (j + 1 < ids.size() && ids[j + 1] == ids[j] + 1) ++j;
        parts << (j > i ? QString("%1:%2").arg(ids[i]).arg(ids[j]) : QString::number(ids[i]));
        i = j + 1;
    }
    return parts;
}

// Number of ids an "mesh.map[0:3]" run names, and its component kind.
static int run_count(const QString& text, QString* kind = nullptr) {
    const int open = text.lastIndexOf('[');
    const int close = text.lastIndexOf(']');
    if (kind) {
        const int dot = text.lastIndexOf('.', open);
        *kind = dot >= 0 && open > dot ? text.mid(dot + 1, open - dot - 1) : QString();
    }
    if (open < 0 || close < open) return 0;
    const QString inside = text.mid(open + 1, close - open - 1);
    const QStringList parts = inside.split(':');
    if (parts.size() == 2) {
        bool ok1 = false, ok2 = false;
        const int a = parts[0].toInt(&ok1), b = parts[1].toInt(&ok2);
        if (ok1 && ok2) return std::abs(b - a) + 1;
    }
    bool ok = false;
    parts[0].toInt(&ok);
    return ok ? 1 : 0;
}

// Soft selection's false-colour ramp (softSelect -scc): five numbers per point, red, green, blue, weight and
// interpolation (0 held, otherwise linear). The same ramp the viewport uses for its falloff heat map.
static QColor soft_ramp_color(const QString& curve, double weight) {
    struct Point { double w, r, g, b; bool held; };
    const QString text = curve.trimmed().isEmpty() ? QStringLiteral("0,0,0,0,1,1,0,0,0.5,1,1,1,0,1,1") : curve;
    QVector<double> nums;
    for (const QString& part : text.split(',', Qt::SkipEmptyParts)) {
        bool ok = false;
        const double v = part.trimmed().toDouble(&ok);
        if (ok) nums.append(v);
    }
    QVector<Point> pts;
    for (int i = 0; i + 4 < nums.size(); i += 5)
        pts.append(Point{nums[i + 3], nums[i], nums[i + 1], nums[i + 2], int(nums[i + 4]) == 0});
    if (pts.isEmpty()) pts.append(Point{0.0, 0.0, 0.0, 0.0, false});
    if (pts.size() == 1) pts.append(Point{1.0, pts[0].r, pts[0].g, pts[0].b, false});
    std::sort(pts.begin(), pts.end(), [](const Point& a, const Point& b) { return a.w < b.w; });
    const double x = std::clamp(weight, 0.0, 1.0);
    auto color = [](double r, double g, double b) {
        return QColor(int(std::clamp(r, 0.0, 1.0) * 255.0 + 0.5), int(std::clamp(g, 0.0, 1.0) * 255.0 + 0.5),
                      int(std::clamp(b, 0.0, 1.0) * 255.0 + 0.5));
    };
    if (x <= pts.first().w) return color(pts.first().r, pts.first().g, pts.first().b);
    if (x >= pts.last().w) return color(pts.last().r, pts.last().g, pts.last().b);
    for (int i = 0; i + 1 < pts.size(); ++i) {
        const Point& a = pts[i];
        const Point& b = pts[i + 1];
        if (x < a.w || x > b.w) continue;
        const double t = a.held || b.w - a.w <= 1e-9 ? 0.0 : (x - a.w) / (b.w - a.w);
        return color(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t);
    }
    return color(pts.last().r, pts.last().g, pts.last().b);
}

static QColor uv_blend(const QColor& a, const QColor& b, double t) {
    return QColor(int(a.red() + (b.red() - a.red()) * t), int(a.green() + (b.green() - a.green()) * t),
                  int(a.blue() + (b.blue() - a.blue()) * t));
}

// ---------------------------------------------------------------------------------------------------------------------
// Canvas

UvCanvas::UvCanvas(QWidget* parent) : QWidget(parent) {
    setObjectName("uvCanvas");
    setFocusPolicy(Qt::StrongFocus);
    setMouseTracking(true);
    setMinimumSize(240, 240);
    // Pointer picking and edit modes keep the regular pointer on the UV canvas.
    setCursor(Qt::ArrowCursor);
}

QPointF UvCanvas::to_screen(QPointF uv) const {
    return QPointF(width() / 2.0 + (uv.x() - center_.x()) * scale_, height() / 2.0 - (uv.y() - center_.y()) * scale_);
}

QPointF UvCanvas::to_uv(QPointF p) const {
    return QPointF(center_.x() + (p.x() - width() / 2.0) / scale_, center_.y() - (p.y() - height() / 2.0) / scale_);
}

void UvCanvas::set_data(const QJsonObject& d) {
    meshes_.clear();
    for (const QJsonValue& mv : d["meshes"].toArray()) {
        QJsonObject o = mv.toObject();
        UvMesh m;
        m.path = o["path"].toString();
        for (const QJsonValue& p : o["maps"].toArray()) {
            QJsonArray a = p.toArray();
            m.maps.append(QPointF(a[0].toDouble(), a[1].toDouble()));
            m.map_point.append(a[2].toInt());
        }
        for (const QJsonValue& pv : o["pins"].toArray()) m.pins.append(pv.toDouble());
        for (const QJsonValue& fv : o["faces"].toArray()) {
            QJsonArray a = fv.toArray();
            UvMesh::Face f;
            f.id = a[0].toInt();
            f.shell = a[1].toInt();
            for (const QJsonValue& x : a[2].toArray()) f.maps.append(x.toInt());
            for (const QJsonValue& x : a[3].toArray()) f.edges.append(x.toInt());
            f.area3d = a.size() > 4 ? a[4].toDouble() : 0.0;
            if (a.size() > 5) for (const QJsonValue& w : a[5].toArray()) f.pin.append(w.toDouble());
            if (f.pin.size() != f.maps.size()) {
                f.pin.clear();
                for (int id : f.maps) f.pin.append(id >= 0 && id < m.pins.size() ? m.pins[id] : 0.0);
            }
            m.faces.append(f);
        }
        for (const QJsonValue& bv : o["borders"].toArray()) {
            QJsonArray a = bv.toArray();
            m.borders.append({a[0].toInt(), a[1].toInt(), a[2].toInt()});
        }
        for (const QJsonValue& x : o["selFaces"].toArray()) m.sel_faces.insert(x.toInt());
        for (const QJsonValue& x : o["selEdges"].toArray()) m.sel_edges.insert(x.toInt());
        for (const QJsonValue& x : o["selPoints"].toArray()) m.sel_points.insert(x.toInt());
        // The scene's UV selection, which a view may have changed.
        if (o.contains("selMaps")) {
            QSet<int>& s = uv_sel_[m.path];
            s.clear();
            for (const QJsonValue& x : o["selMaps"].toArray()) s.insert(x.toInt());
        }
        // Selected UVs that no longer exist go.
        if (uv_sel_.contains(m.path)) {
            QSet<int>& s = uv_sel_[m.path];
            for (auto it = s.begin(); it != s.end();) it = *it >= m.maps.size() ? s.erase(it) : std::next(it);
        }
        meshes_.append(m);
    }
    // A mesh no longer shown has no local pick: drop its stale uv_sel_ entry so Select All / sharing never reselects it.
    QStringList stale;
    for (auto it = uv_sel_.begin(); it != uv_sel_.end(); ++it) {
        bool live = false;
        for (const UvMesh& m : meshes_) live = live || m.path == it.key();
        if (!live) stale << it.key();
    }
    for (const QString& k : stale) uv_sel_.remove(k);
    if (!framed_ && !meshes_.isEmpty()) {
        framed_ = true;
        center_ = QPointF(0.5, 0.5);
        scale_ = qMin(width(), height()) * 0.85;
    }
    // An edited pivot belongs to the selection it was placed for: a replaced, cleared or externally changed selection
    // drops it; an object-mode refresh with the same selection keeps it.
    sync_pivot_to_selection();
    refresh_soft();
    update();
}

void UvCanvas::refresh_soft() {
    const QJsonObject s = query("uvSoft").toObject();
    if (s.isEmpty()) return;
    soft_enabled_ = s["enabled"].toBool();
    soft_radius_ = s["radius"].toDouble(0.5);
    soft_mode_ = s["mode"].toString("volume");
    soft_color_curve_ = s["colorCurve"].toString();
    soft_false_color_ = s["falseColor"].toBool(true);
    QHash<QString, QVector<float>> next;
    for (const QJsonValue& mv : s["meshes"].toArray()) {
        const QJsonObject o = mv.toObject();
        QVector<float> w;
        for (const QJsonValue& x : o["weights"].toArray()) w.append(float(x.toDouble()));
        next.insert(o["path"].toString(), w);
    }
    soft_weights_ = next;
    update();
}

void UvCanvas::set_mode(const QString& m) {
    mode_ = m;
    setCursor(Qt::ArrowCursor);
    if (m == "object") cancel_canvas_manipulator();
    // The selection type is the scene's, shared with the views. Object mode shows the shells alone, no UV points (#99).
    if (m == "face" || m == "edge" || m == "uv" || m == "object" || m == "vertex") exec("selectMode", QJsonObject{{"args", QJsonArray{m}}});
    else if (m == "shell") exec("selectType", QJsonObject{{"meshUVShell", true}});
    update();
}

// Object Mode has no on-canvas UV manipulator: drop an active pivot drag or edit-pivot and take back any preview.
void UvCanvas::cancel_canvas_manipulator() {
    pivot_drag_ = false;
    if (drag_ == Mode::Drag) {
        if (applied_) {
            aztek_retract();
            applied_ = false;
        }
        drag_ = Mode::None;
    }
    if (editing_pivot) set_editing_pivot(false);
}

QStringList UvCanvas::mesh_paths() const {
    QStringList out;
    for (const UvMesh& m : meshes_) out << m.path;
    return out;
}

void UvCanvas::select_all_uvs(bool invert) {
    const QString old_key = selection_key();
    for (const UvMesh& m : meshes_) {
        QSet<int>& s = uv_sel_[m.path];
        QSet<int> next;
        for (int i = 0; i < m.maps.size(); ++i)
            if (!invert || !s.contains(i)) next.insert(i);
        s = next;
    }
    if (mode_ != "uv" && mode_ != "shell") {
        mode_ = "uv";
        exec("selectMode", QJsonObject{{"args", QJsonArray{"uv"}}});
    }
    // Select All (and an inverted selection that changes the selection) starts a new selection: drop its old pivot.
    if (!invert || active_maps().isEmpty() || selection_key() != old_key) {
        const bool had = has_pivot;
        has_pivot = false;
        pivot_drag_ = false;
        if (had) emit pivotChanged();
    }
    pivot_sel_key_ = selection_key();
    update();
    emit picked();
}

void UvCanvas::clear_uv_selection() {
    uv_sel_.clear();
    has_pivot = false;
    pivot_drag_ = false;
    pivot_sel_key_.clear();
    pick_hist_.clear();
    if (editing_pivot) set_editing_pivot(false);
    // Clear the scene selection as Select > Clear does, so the editor does not reload the old UVs on refresh.
    exec("select", QJsonObject{{"clear", true}});
    Host::get()->poke();
    update();
}

QPointF UvCanvas::pivot() const {
    if (has_pivot) return pivot_uv;
    QRectF b;
    if (pivot_use_uv_area_) {
        b = pivot_area_;
    } else {
        // A single selected UV gives a zero-size bounds rect, which is null in Qt but is still a valid pivot.
        if (!has_selection()) return QPointF(-1e9, -1e9);
        b = selection_bounds();
    }
    const int k = qBound(0, pivot_preset_, 8);
    const double x = b.left() + b.width() * (k % 3) * 0.5;
    const double y = b.bottom() - b.height() * (k / 3) * 0.5;
    return QPointF(x, y);
}

void UvCanvas::set_pivot(QPointF uv) {
    pivot_uv = uv;
    has_pivot = true;
    pivot_sel_key_ = selection_key();
    update();
    emit pivotChanged();
}

void UvCanvas::set_editing_pivot(bool on) {
    if (on && mode_ == "object") {
        if (!editing_pivot) emit editingPivotChanged(false);
        return;
    }
    if (editing_pivot == on) return;
    editing_pivot = on;
    pivot_drag_ = false;
    update();
    emit editingPivotChanged(on);
}

void UvCanvas::set_pivot_preset(int preset) {
    pivot_preset_ = qBound(0, preset, 8);
    has_pivot = false;
    update();
    emit pivotChanged();
}

void UvCanvas::set_pivot_use_uv_area(bool on) {
    pivot_use_uv_area_ = on;
    if (on) has_pivot = false;
    update();
    emit pivotChanged();
}

void UvCanvas::set_pivot_area(const QRectF& area) {
    QRectF r = area.normalized();
    if (r.width() <= 0) r.setWidth(1e-6);
    if (r.height() <= 0) r.setHeight(1e-6);
    pivot_area_ = r;
    pivot_use_uv_area_ = true;
    has_pivot = false;
    update();
    emit pivotChanged();
}

void UvCanvas::reset_pivot() {
    has_pivot = false;
    pivot_drag_ = false;
    pivot_sel_key_.clear();
    pivot_preset_ = 4;
    pivot_use_uv_area_ = false;
    pivot_area_ = QRectF(0.0, 0.0, 1.0, 1.0);
    set_editing_pivot(false);
    update();
    emit pivotChanged();
}

// Split separates every selected UV from its neighbours along the edges they share, as the reference's SplitUV does.
void UvCanvas::split_selected() {
    QJsonArray edges;
    for (const UvMesh& m : meshes_) {
        const QSet<int> maps = uv_sel_.value(m.path);
        QSet<int> ids;
        for (const auto& fc : m.faces) {
            if (mode_ == "face" && m.sel_faces.contains(fc.id))
                for (int e : fc.edges) ids.insert(e);
            for (int k = 0; k < fc.edges.size(); ++k) {
                if (mode_ == "edge" && m.sel_edges.contains(fc.edges[k])) ids.insert(fc.edges[k]);
                else if (maps.contains(fc.maps[k]) || maps.contains(fc.maps[(k + 1) % fc.maps.size()])) ids.insert(fc.edges[k]);
            }
        }
        for (const QString& run : id_runs(ids.values())) edges.append(QString("%1.e[%2]").arg(m.path, run));
    }
    if (edges.isEmpty()) {
        // No UVs picked here: cut the edges picked in the scene.
        for (const QJsonValue& v : ask("ls", QJsonObject{{"selection", true}, {"flatten", true}}).toArray())
            if (v.toString().contains(".e[")) edges.append(v);
    }
    if (edges.isEmpty()) return;
    exec("polyMapCut", QJsonObject{{"args", edges}});
    Host::get()->poke();
    update();
}

QPointF UvCanvas::snap_pivot(QPointF pos) const {
    const QPointF uv = to_uv(pos);
    // Snapping is key-held as in the viewport: X to the grid, V to the nearest UV vertex, free when neither is held.
    if (x_held_) {
        const double step = grid_step();
        return QPointF(std::round(uv.x() / step) * step, std::round(uv.y() / step) * step);
    }
    if (v_held_) {
        double best = 14.0;
        QPointF snap;
        bool hit = false;
        for (const UvMesh& m : meshes_)
            for (const QPointF& p : m.maps) {
                const double d = QLineF(to_screen(p), pos).length();
                if (d < best) {
                    best = d;
                    snap = p;
                    hit = true;
                }
            }
        if (hit) return snap;
    }
    return uv;
}


void UvCanvas::follow_mode(const QString& m) {
    mode_ = m;
    setCursor(Qt::ArrowCursor);
    if (m == "object") cancel_canvas_manipulator();
    update();
}

void UvCanvas::share_uv_selection() {
    QJsonArray names;
    for (auto it = uv_sel_.begin(); it != uv_sel_.end(); ++it) {
        QList<int> ids = it.value().values();
        std::sort(ids.begin(), ids.end());
        for (int id : ids) names.append(QString("%1.map[%2]").arg(it.key()).arg(id));
    }
    if (names.isEmpty()) {
        // Nothing picked: the meshes stay, their UVs go.
        QJsonArray objs;
        for (const UvMesh& m : meshes_) objs.append(m.path);
        exec("select", QJsonObject{{"args", objs}});
    } else {
        exec("select", QJsonObject{{"args", names}});
    }
    if (mode_ == "shell") exec("selectType", QJsonObject{{"meshUVShell", true}});
    else if (mode_ == "uv") exec("selectMode", QJsonObject{{"args", QJsonArray{"uv"}}});
    refresh_soft();
}

void UvCanvas::set_tool(const QString& t) {
    // The shell tool is the move tool picking whole shells.
    if (t == "shell") {
        set_mode("shell");
        tool_ = "move";
    } else {
        tool_ = t;
    }
    lasso_.clear();
    path_map_ = -1;
    if (tool_ == "lattice") lattice_reset();
    update();
    emit toolChanged();
}

// A fresh lattice over the selected UVs, a little bigger than they are.
void UvCanvas::lattice_reset() {
    lat_pts_.clear();
    QRectF b = selection_bounds();
    if (!has_selection()) {
        lat_box_ = QRectF();
        return;
    }
    const double pad = std::max(b.width(), b.height()) * 0.05 + 1e-3;
    lat_box_ = b.adjusted(-pad, -pad, pad, pad);
    for (int j = 0; j < lat_n_; ++j)
        for (int i = 0; i < lat_n_; ++i)
            lat_pts_.append(QPointF(lat_box_.left() + lat_box_.width() * i / (lat_n_ - 1), lat_box_.top() + lat_box_.height() * j / (lat_n_ - 1)));
}

void UvCanvas::lattice_apply(bool final) {
    if (applied_) aztek_retract();
    applied_ = false;
    if (lat_box_.isNull() || drag_targets_.isEmpty()) return;
    QJsonArray pts;
    for (const QPointF& p : lat_pts_) pts << p.x() << p.y();
    const QJsonObject call{{"args", drag_targets_}, {"columns", lat_n_}, {"rows", lat_n_}, {"box", QJsonArray{lat_box_.left(), lat_box_.top(), lat_box_.right(), lat_box_.bottom()}}, {"points", pts}};
    QJsonValue r = final ? exec("texLatticeUVs", call) : exec_quiet("texLatticeUVs", call);
    applied_ = !final && !r.isUndefined();
    Host::get()->poke();
}

// A left press with one of the tools that are not a manipulator. True when it was taken.
void UvCanvas::tool_press(QMouseEvent* e) {
    QPointF pos = e->position();
    bool ctrl = e->modifiers() & Qt::ControlModifier;
    if (tool_ == "lasso") {
        drag_ = Mode::Lasso;
        lasso_.clear();
        lasso_ << pos;
    } else if (tool_ == "window") {
        drag_ = Mode::Pan;
    } else if (tool_ == "tweak") {
        // The nearest UV, picked and dragged at once.
        double best = 14;
        QString mesh;
        int id = -1;
        for (const UvMesh& m : meshes_)
            for (int i = 0; i < m.maps.size(); ++i) {
                double d = QLineF(to_screen(m.maps[i]), pos).length();
                if (d < best) best = d, mesh = m.path, id = i;
            }
        if (id < 0) return;
        uv_sel_.clear();
        has_pivot = false;
        pivot_drag_ = false;
        uv_sel_[mesh].insert(id);
        mode_ = "uv";
        drag_ = Mode::Drag;
        handle_ = 3;
        pivot_ = selection_center();
        applied_ = false;
        drag_targets_ = targets();
        emit picked();
        update();
    } else if (tool_ == "cut") {
        // Click an edge: cut it. Ctrl-click: sew it.
        double best = 8;
        QString mesh;
        int edge = -1;
        for (const UvMesh& m : meshes_)
            for (const auto& fc : m.faces)
                for (int k = 0; k < fc.edges.size(); ++k) {
                    QLineF l(to_screen(m.maps[fc.maps[k]]), to_screen(m.maps[fc.maps[(k + 1) % fc.maps.size()]]));
                    double t = qBound(0.0, QPointF::dotProduct(pos - l.p1(), l.p2() - l.p1()) / qMax(1e-9, l.length() * l.length()), 1.0);
                    double d = QLineF(l.pointAt(t), pos).length();
                    if (d < best) best = d, mesh = m.path, edge = fc.edges[k];
                }
        if (edge < 0) return;
        exec(ctrl ? "polyMapSew" : "polyMapCut", QJsonObject{{"args", QJsonArray{QString("%1.e[%2]").arg(mesh).arg(edge)}}});
        Host::get()->poke();
    } else if (tool_ == "sew") {
        // The Sew brush: the edge clicked sewn.
        double best = 8;
        QString mesh;
        int edge = -1;
        for (const UvMesh& m : meshes_)
            for (const auto& fc : m.faces)
                for (int k = 0; k < fc.edges.size(); ++k) {
                    QLineF l(to_screen(m.maps[fc.maps[k]]), to_screen(m.maps[fc.maps[(k + 1) % fc.maps.size()]]));
                    double t = qBound(0.0, QPointF::dotProduct(pos - l.p1(), l.p2() - l.p1()) / qMax(1e-9, l.length() * l.length()), 1.0);
                    double d = QLineF(l.pointAt(t), pos).length();
                    if (d < best) best = d, mesh = m.path, edge = fc.edges[k];
                }
        if (edge < 0) return;
        exec("polyMapSew", QJsonObject{{"args", QJsonArray{QString("%1.e[%2]").arg(mesh).arg(edge)}}});
        Host::get()->poke();
    } else if (tool_ == "path") {
        pick_path(pos);
    } else if (tool_ == "smooth") {
        // A press runs the unfold over the selected UVs, or the meshes shown.
        QJsonArray t = targets();
        exec("u3dUnfold", t.isEmpty() ? QJsonObject() : QJsonObject{{"args", t}});
        Host::get()->poke();
    }
}

// What the lasso drew round, as a UV selection.
void UvCanvas::pick_lasso(Qt::KeyboardModifiers mods) {
    bool ctrl = mods & Qt::ControlModifier, shift = mods & Qt::ShiftModifier;
    if (mode_ == "object") {
        // Object mode stays object mode (#99): the meshes with a UV in the lasso.
        QJsonArray names;
        for (const UvMesh& m : meshes_)
            for (const QPointF& uv : m.maps)
                if (lasso_.containsPoint(to_screen(uv), Qt::OddEvenFill)) {
                    names.append(m.path);
                    break;
                }
        lasso_.clear();
        update();
        if (names.isEmpty()) return;
        QJsonObject call{{"args", names}};
        if (ctrl && shift) call["add"] = true;
        else if (ctrl) call["deselect"] = true;
        else if (shift) call["toggle"] = true;
        exec("select", call);
        return;
    }
    if (!ctrl && !shift) {
        uv_sel_.clear();
        has_pivot = false;
    }
    if (mode_ != "shell") mode_ = "uv";
    // As a click: Shift toggles, Ctrl removes, Ctrl+Shift adds (#114).
    for (const UvMesh& m : meshes_)
        for (int i = 0; i < m.maps.size(); ++i)
            if (lasso_.containsPoint(to_screen(m.maps[i]), Qt::OddEvenFill)) {
                if (ctrl && !shift) uv_sel_[m.path].remove(i);
                else if (shift && !ctrl && uv_sel_[m.path].contains(i)) uv_sel_[m.path].remove(i);
                else uv_sel_[m.path].insert(i);
            }
    sync_pivot_to_selection();
    lasso_.clear();
    emit picked();
    update();
}

// The nearest UV: the shortest way along the UV edges from the last one picked is selected.
void UvCanvas::pick_path(QPointF pos) {
    double best = 14;
    int mi = -1, id = -1;
    for (int k = 0; k < meshes_.size(); ++k)
        for (int i = 0; i < meshes_[k].maps.size(); ++i) {
            double d = QLineF(to_screen(meshes_[k].maps[i]), pos).length();
            if (d < best) best = d, mi = k, id = i;
        }
    if (mi < 0) return;
    const UvMesh& m = meshes_[mi];
    mode_ = "uv";
    if (path_mesh_ != m.path || path_map_ < 0) {
        uv_sel_.clear();
        has_pivot = false;
        uv_sel_[m.path].insert(id);
    } else {
        // Dijkstra over the maps, by length in UV space.
        QHash<int, QList<int>> next;
        for (const auto& fc : m.faces)
            for (int k = 0; k < fc.maps.size(); ++k) {
                int a = fc.maps[k], b = fc.maps[(k + 1) % fc.maps.size()];
                next[a] << b;
                next[b] << a;
            }
        QHash<int, double> dist{{path_map_, 0.0}};
        QHash<int, int> from;
        QSet<int> done;
        while (true) {
            int cur = -1;
            double low = 1e300;
            for (auto it = dist.begin(); it != dist.end(); ++it)
                if (!done.contains(it.key()) && it.value() < low) low = it.value(), cur = it.key();
            if (cur < 0 || cur == id) break;
            done.insert(cur);
            for (int n : next.value(cur)) {
                double d = low + QLineF(m.maps[cur], m.maps[n]).length();
                if (!dist.contains(n) || d < dist[n]) {
                    dist[n] = d;
                    from[n] = cur;
                }
            }
        }
        QSet<int>& s = uv_sel_[m.path];
        s.insert(id);
        for (int at = id; from.contains(at); at = from[at]) s.insert(from[at]);
    }
    path_mesh_ = m.path;
    path_map_ = id;
    sync_pivot_to_selection();
    emit picked();
    update();
}

QHash<int, QSet<int>> UvCanvas::active_maps() const {
    QHash<int, QSet<int>> out;
    for (int mi = 0; mi < meshes_.size(); ++mi) {
        const UvMesh& m = meshes_[mi];
        QSet<int> s;
        if (mode_ == "uv" || mode_ == "shell") {
            s = uv_sel_.value(m.path);
        } else if (mode_ == "face") {
            for (const auto& f : m.faces)
                if (m.sel_faces.contains(f.id))
                    for (int x : f.maps) s.insert(x);
        } else if (mode_ == "edge") {
            for (const auto& f : m.faces)
                for (int k = 0; k < f.edges.size(); ++k)
                    if (m.sel_edges.contains(f.edges[k])) {
                        s.insert(f.maps[k]);
                        s.insert(f.maps[(k + 1) % f.maps.size()]);
                    }
        } else if (mode_ == "vertex") {
            for (int i = 0; i < m.maps.size() && i < m.map_point.size(); ++i)
                if (m.sel_points.contains(m.map_point[i])) s.insert(i);
        } else if (mode_ == "object") {
            // Toolkit/menu transforms work on the whole UV set of each shown object in Object Mode.
            for (int i = 0; i < m.maps.size(); ++i) s.insert(i);
        }
        if (!s.isEmpty()) out[mi] = s;
    }
    return out;
}

void UvCanvas::pin_stats(bool& has_selection, bool& any_selected_pinned, bool& all_selected_pinned, bool& any_pinned) const {
    const auto am = active_maps();
    int selected = 0, pinned = 0;
    any_pinned = false;
    for (int mi = 0; mi < meshes_.size(); ++mi) {
        const UvMesh& m = meshes_[mi];
        for (int i = 0; i < m.pins.size(); ++i)
            if (m.pins[i] > 0.0) any_pinned = true;
        for (int id : am.value(mi)) {
            if (id < 0 || id >= m.pins.size()) continue;
            ++selected;
            if (m.pins[id] > 0.0) ++pinned;
        }
    }
    has_selection = selected > 0;
    any_selected_pinned = pinned > 0;
    all_selected_pinned = selected > 0 && pinned == selected;
}

// What the current selection is, per shown mesh: paths and selected UV/face/edge/vertex ids. Used to tell whether a
// manual pivot still belongs to the selection it was placed for.
QString UvCanvas::selection_key() const {
    auto ids = [](QList<int> list) {
        std::sort(list.begin(), list.end());
        QStringList out;
        for (int v : list) out << QString::number(v);
        return out.join(",");
    };
    QStringList parts;
    for (const UvMesh& m : meshes_) {
        parts << QString("%1|uv:%2|f:%3|e:%4|p:%5")
                     .arg(m.path, ids(uv_sel_.value(m.path).values()), ids(m.sel_faces.values()),
                          ids(m.sel_edges.values()), ids(m.sel_points.values()));
    }
    return parts.join(";");
}

void UvCanvas::sync_pivot_to_selection() {
    const bool cleared = meshes_.isEmpty() || (mode_ != "object" && active_maps().isEmpty());
    if (!has_pivot) {
        if (cleared) pivot_sel_key_.clear();
        return;
    }
    if (cleared || selection_key() != pivot_sel_key_) {
        has_pivot = false;
        pivot_drag_ = false;
        pivot_sel_key_.clear();
        emit pivotChanged();
    }
}

QJsonArray UvCanvas::targets() const {
    QJsonArray out;
    auto am = active_maps();
    for (auto it = am.begin(); it != am.end(); ++it)
        for (const QString& run : id_runs(it.value().values())) out.append(QString("%1.map[%2]").arg(meshes_[it.key()].path, run));
    return out;
}

QPointF UvCanvas::selection_center() const {
    auto am = active_maps();
    double lx = 1e18, ly = 1e18, hx = -1e18, hy = -1e18;
    for (auto it = am.begin(); it != am.end(); ++it)
        for (int id : it.value()) {
            QPointF p = meshes_[it.key()].maps[id];
            lx = qMin(lx, p.x()), ly = qMin(ly, p.y()), hx = qMax(hx, p.x()), hy = qMax(hy, p.y());
        }
    if (lx > hx) return QPointF(-1e9, -1e9);
    return QPointF((lx + hx) / 2, (ly + hy) / 2);
}

QPointF UvCanvas::display_center() const {
    const QRectF b = selection_bounds();
    if (has_selection()) return b.center();
    double lx = 1e18, ly = 1e18, hx = -1e18, hy = -1e18;
    for (const UvMesh& m : meshes_)
        for (const QPointF& p : m.maps) {
            lx = qMin(lx, p.x()); ly = qMin(ly, p.y());
            hx = qMax(hx, p.x()); hy = qMax(hy, p.y());
        }
    if (lx > hx) return QPointF(0.0, 0.0);
    return QPointF((lx + hx) * 0.5, (ly + hy) * 0.5);
}

QRectF UvCanvas::selection_bounds() const {
    auto am = active_maps();
    double lx = 1e18, ly = 1e18, hx = -1e18, hy = -1e18;
    for (auto it = am.begin(); it != am.end(); ++it)
        for (int id : it.value()) {
            QPointF p = meshes_[it.key()].maps[id];
            lx = qMin(lx, p.x()), ly = qMin(ly, p.y()), hx = qMax(hx, p.x()), hy = qMax(hy, p.y());
        }
    if (lx > hx) return QRectF();
    return QRectF(QPointF(lx, ly), QPointF(hx, hy));
}

bool UvCanvas::has_selection() const {
    return !active_maps().isEmpty();
}

void UvCanvas::remember_view() {
    // Steps a moment apart are one change, as a wheel's turn is.
    const qint64 now = QDateTime::currentMSecsSinceEpoch();
    if (!view_back_.isEmpty() && now - last_view_push_ < 400) {
        last_view_push_ = now;
        return;
    }
    last_view_push_ = now;
    view_back_.append({center_, scale_});
    if (view_back_.size() > 100) view_back_.removeFirst();
    view_ahead_.clear();
}

void UvCanvas::undo_view(bool redo) {
    QVector<ViewState>& from = redo ? view_ahead_ : view_back_;
    QVector<ViewState>& to = redo ? view_back_ : view_ahead_;
    if (from.isEmpty()) return;
    to.append({center_, scale_});
    const ViewState v = from.takeLast();
    center_ = v.center;
    scale_ = v.scale;
    update();
}

void UvCanvas::frame(bool selected) {
    remember_view();
    double lx = 1e18, ly = 1e18, hx = -1e18, hy = -1e18;
    auto am = active_maps();
    for (int mi = 0; mi < meshes_.size(); ++mi)
        for (int i = 0; i < meshes_[mi].maps.size(); ++i) {
            if (selected && !am.value(mi).contains(i)) continue;
            QPointF p = meshes_[mi].maps[i];
            lx = qMin(lx, p.x()), ly = qMin(ly, p.y()), hx = qMax(hx, p.x()), hy = qMax(hy, p.y());
        }
    if (lx > hx) {
        if (selected) return frame(false);
        lx = ly = 0, hx = hy = 1;
    }
    center_ = QPointF((lx + hx) / 2, (ly + hy) / 2);
    double span = qMax(qMax(hx - lx, hy - ly), 0.05);
    scale_ = qMin(width(), height()) * 0.85 / span;
    update();
}

void UvCanvas::set_image(const QString& path, QPointF repeat, QPointF offset) {
    image_repeat_ = repeat;
    image_offset_ = offset;
    if (path == image_path_) return;
    image_path_ = path;
    image_ = QImage();
    if (path.isEmpty()) return;
    int w = 0, h = 0;
    QByteArray utf = path.toUtf8();
    if (unsigned char* data = aztek_image_load(utf.constData(), &w, &h)) {
        image_ = QImage(data, w, h, QImage::Format_RGBA8888).copy();
        aztek_image_free(data, w, h);
    }
}

void UvCanvas::paintEvent(QPaintEvent*) {
    QPainter p(this);
    // Classic keeps the reference's light grey canvas, grid, dark numbers and axes; other themes take the canvas
    // from the active theme and keep the UV overlays semantic with readable contrast.
    const bool classic = classic_theme();
    const QColor canvasBg = classic ? QColor(161, 161, 161) : palette().color(QPalette::Base);
    const QColor checkerOdd = classic ? QColor(165, 165, 165) : uv_blend(canvasBg, palette().color(QPalette::Text), 0.06);
    const QColor checkerEven = classic ? QColor(128, 128, 128) : uv_blend(canvasBg, palette().color(QPalette::Text), 0.16);
    p.fillRect(rect(), canvasBg);
    QRectF unit(to_screen(QPointF(0, 1)), to_screen(QPointF(1, 0)));
    if (show_checker) {
        int n = 8;
        for (int i = 0; i < n; ++i)
            for (int j = 0; j < n; ++j) {
                QRectF c(unit.left() + unit.width() * i / n, unit.top() + unit.height() * j / n, unit.width() / n, unit.height() / n);
                p.fillRect(c, (i + j) % 2 ? checkerOdd : checkerEven);
            }
    }
    // The image: one tile per repeat over the 0-1 square, as the material maps it.
    if (show_image && !image_.isNull() && image_repeat_.x() > 0 && image_repeat_.y() > 0) {
        double tu = 1.0 / image_repeat_.x(), tv = 1.0 / image_repeat_.y();
        double u0 = -image_offset_.x() * tu, v0 = -image_offset_.y() * tv;
        // The channels and range asked for: RGB drops the alpha, Alpha shows it as grey; Image Range stretches the
        // values between its ends to the whole range.
        QImage shown = image_;
        if (image_channels != 1 || image_lo > 0.0 || image_hi < 1.0 || image_exposure != 0.0 || image_gamma != 1.0) {
            shown = image_.convertToFormat(QImage::Format_RGBA8888);
            const double span = std::max(image_hi - image_lo, 1e-6);
            const double gain = std::pow(2.0, image_exposure), inv_gamma = 1.0 / std::max(image_gamma, 1e-3);
            auto range = [&](int c) {
                const double x = std::clamp((c / 255.0 * gain - image_lo) / span, 0.0, 1.0);
                return int(std::pow(x, inv_gamma) * 255.0 + 0.5);
            };
            for (int y = 0; y < shown.height(); ++y) {
                uchar* row = shown.scanLine(y);
                for (int x = 0; x < shown.width(); ++x) {
                    uchar* px = row + x * 4;
                    if (image_channels == 2) px[0] = px[1] = px[2] = px[3];
                    for (int k = 0; k < 3; ++k) px[k] = uchar(range(px[k]));
                    if (image_channels != 1) px[3] = 255;
                }
            }
        }
        // Image Ratio: the image keeps its own proportions, its height fitted to the tile.
        double ratio = image_ratio && shown.height() > 0 ? double(shown.width()) / shown.height() : 1.0;
        p.save();
        p.setClipRect(image_ratio ? QRectF(to_screen(QPointF(0, 1)), to_screen(QPointF(ratio, 0))) : unit);
        p.setRenderHint(QPainter::SmoothPixmapTransform, !image_unfiltered);
        p.setOpacity((dim_image ? 0.45 : 1.0) * image_opacity);
        for (double v = v0 - std::ceil(v0 / tv) * tv; v < 1.0; v += tv)
            for (double u = u0 - std::ceil(u0 / tu) * tu; u < ratio; u += tu)
                p.drawImage(QRectF(to_screen(QPointF(u, v + tv)), to_screen(QPointF(u + tu * ratio, v))), shown);
        p.restore();
    }
    // Pinning: a cyan overlay inside pinned faces, fading across adjacent faces by per-corner pin weight,
    // drawn under the grid, wireframe and selected UV markers so they stay on top.
    {
        bool anyPin = false;
        for (const UvMesh& m : meshes_) for (double w : m.pins) if (w > 0.0) { anyPin = true; break; }
        if (anyPin) {
            // Reference pin gradient sampled from the capture: grey to cyan, as a source-over RGBA ramp.
            static const QVector<QRgb> ramp = [] {
                static const int table[26][3] = {
                    {161, 161, 161}, {157, 164, 168}, {149, 170, 179}, {141, 175, 188}, {132, 180, 195},
                    {123, 184, 201}, {113, 188, 206}, {103, 192, 210}, {91, 195, 213}, {77, 198, 216},
                    {60, 201, 219}, {35, 204, 221}, {0, 206, 223}, {0, 208, 225}, {0, 210, 227},
                    {0, 212, 228}, {0, 214, 229}, {0, 216, 231}, {0, 218, 232}, {0, 219, 233},
                    {0, 221, 234}, {0, 222, 235}, {0, 224, 236}, {0, 225, 236}, {0, 226, 237},
                    {0, 227, 238},
                };
                const double bg = 161.0;
                QVector<QRgb> out(256);
                out[0] = 0;
                for (int i = 1; i < 256; ++i) {
                    const double t = double(i) / 255.0 * 25.0;
                    const int a = qMin(25, int(std::floor(t)));
                    const int b = qMin(25, a + 1);
                    const double f = t - a;
                    const double r = table[a][0] + (table[b][0] - table[a][0]) * f;
                    const double g = table[a][1] + (table[b][1] - table[a][1]) * f;
                    const double bl = table[a][2] + (table[b][2] - table[a][2]) * f;
                    // Least alpha reproducing the captured colour over the canvas grey.
                    double alpha = 0.0;
                    if (r < bg) alpha = qMax(alpha, (bg - r) / bg);
                    if (g > bg) alpha = qMax(alpha, (g - bg) / (255.0 - bg));
                    if (bl > bg) alpha = qMax(alpha, (bl - bg) / (255.0 - bg));
                    alpha = qBound(0.0, alpha, 1.0);
                    const double sr = alpha > 1e-9 ? qBound(0.0, (r - bg * (1.0 - alpha)) / alpha, 255.0) : 0.0;
                    const double sg = alpha > 1e-9 ? qBound(0.0, (g - bg * (1.0 - alpha)) / alpha, 255.0) : 0.0;
                    const double sb = alpha > 1e-9 ? qBound(0.0, (bl - bg * (1.0 - alpha)) / alpha, 255.0) : 0.0;
                    out[i] = qPremultiply(qRgba(int(std::lround(sr)), int(std::lround(sg)), int(std::lround(sb)), int(std::lround(alpha * 255.0))));
                }
                return out;
            }();
            QImage overlay(width(), height(), QImage::Format_ARGB32_Premultiplied);
            overlay.fill(Qt::transparent);
            for (const UvMesh& m : meshes_) {
                for (const UvMesh::Face& fc : m.faces) {
                    const int n = fc.maps.size();
                    if (n < 3 || fc.pin.size() < n) continue;
                    bool facePin = false;
                    for (double w : fc.pin) if (w > 0.0) { facePin = true; break; }
                    if (!facePin) continue;
                    QVector<QPointF> pts(n);
                    for (int k = 0; k < n; ++k) pts[k] = to_screen(m.maps[fc.maps[k]]);
                    auto raster = [&](const QPointF& a, const QPointF& b, const QPointF& c, double wa, double wb, double wc) {
                        const double d = (b.y() - c.y()) * (a.x() - c.x()) + (c.x() - b.x()) * (a.y() - c.y());
                        if (std::abs(d) < 1e-9) return;
                        const int x0 = qBound(0, int(std::floor(qMin(a.x(), qMin(b.x(), c.x())))) - 1, overlay.width() - 1);
                        const int x1 = qBound(0, int(std::ceil(qMax(a.x(), qMax(b.x(), c.x())))) + 1, overlay.width() - 1);
                        const int y0 = qBound(0, int(std::floor(qMin(a.y(), qMin(b.y(), c.y())))) - 1, overlay.height() - 1);
                        const int y1 = qBound(0, int(std::ceil(qMax(a.y(), qMax(b.y(), c.y())))) + 1, overlay.height() - 1);
                        if (x1 < x0 || y1 < y0) return;
                        for (int y = y0; y <= y1; ++y) {
                            QRgb* row = reinterpret_cast<QRgb*>(overlay.scanLine(y));
                            for (int x = x0; x <= x1; ++x) {
                                const double px = x + 0.5, py = y + 0.5;
                                const double l1 = ((b.y() - c.y()) * (px - c.x()) + (c.x() - b.x()) * (py - c.y())) / d;
                                const double l2 = ((c.y() - a.y()) * (px - c.x()) + (a.x() - c.x()) * (py - c.y())) / d;
                                const double l3 = 1.0 - l1 - l2;
                                if (l1 < -1e-5 || l2 < -1e-5 || l3 < -1e-5) continue;
                                const double w = qBound(0.0, l1 * wa + l2 * wb + l3 * wc, 1.0);
                                if (w <= 0.0) continue;
                                const QRgb src = ramp[int(w * 255.0 + 0.5)];
                                const int sa = qAlpha(src);
                                if (sa == 0) continue;
                                const QRgb dst = row[x];
                                if (qAlpha(dst) == 0) { row[x] = src; continue; }
                                const int inv = 255 - sa;
                                const int da = qAlpha(dst);
                                const int oa = qBound(0, sa + da * inv / 255, 255);
                                const int orr = qBound(0, qRed(src) + qRed(dst) * inv / 255, 255);
                                const int og = qBound(0, qGreen(src) + qGreen(dst) * inv / 255, 255);
                                const int ob = qBound(0, qBlue(src) + qBlue(dst) * inv / 255, 255);
                                row[x] = qRgba(orr, og, ob, oa);
                            }
                        }
                    };
                    for (int k = 1; k + 1 < n; ++k)
                        raster(pts[0], pts[k], pts[k + 1], fc.pin[0], fc.pin[k], fc.pin[k + 1]);
                }
            }
            p.drawImage(0, 0, overlay);
        }
    }
    QPointF lo = to_uv(QPointF(0, height())), hi = to_uv(QPointF(width(), 0));
    const double step = grid_step();
    const QColor grid_color = classic ? QColor(83, 83, 83) : uv_blend(canvasBg, palette().color(QPalette::Text), 0.22);
    p.setPen(QPen(grid_color, 1.0));
    if (show_grid) {
        for (double u = std::floor(lo.x() / step) * step; u <= hi.x() + 1e-9; u += step) {
            const double x = std::floor(to_screen(QPointF(u, 0)).x()) + 0.5;
            p.drawLine(QPointF(x, 0), QPointF(x, height()));
        }
        for (double v = std::floor(lo.y() / step) * step; v <= hi.y() + 1e-9; v += step) {
            const double y = std::floor(to_screen(QPointF(0, v)).y()) + 0.5;
            p.drawLine(QPointF(0, y), QPointF(width(), y));
        }
    }
    // Coordinate axes: positive U red and positive V green up to half a tile, blue elsewhere.
    const QPointF origin = to_screen(QPointF(0, 0));
    const double mid_u = to_screen(QPointF(0.5, 0)).x();
    const double mid_v = to_screen(QPointF(0, 0.5)).y();
    if (show_grid) {
        const bool dark = !classic && active_theme().dark();
        const QColor axisBlue = classic ? QColor(0, 0, 217) : (dark ? QColor(110, 150, 255) : QColor(0, 0, 217));
        const QColor axisGreen = classic ? QColor(0, 217, 0) : (dark ? QColor(80, 225, 120) : QColor(0, 217, 0));
        const QColor axisRed = classic ? QColor(245, 0, 0) : (dark ? QColor(255, 100, 100) : QColor(245, 0, 0));
        p.setPen(QPen(axisBlue, 1.0));
        p.drawLine(QPointF(origin.x(), 0), QPointF(origin.x(), qMin<double>(height(), mid_v)));
        p.drawLine(QPointF(origin.x(), qMax<double>(mid_v, origin.y())), QPointF(origin.x(), height()));
        p.setPen(QPen(axisGreen, 1.0));
        p.drawLine(QPointF(origin.x(), qBound<double>(0, mid_v, height())), QPointF(origin.x(), qBound<double>(0, origin.y(), height())));
        p.setPen(QPen(axisBlue, 1.0));
        p.drawLine(QPointF(0, origin.y()), QPointF(qBound<double>(0, origin.x(), width()), origin.y()));
        p.drawLine(QPointF(qBound<double>(0, mid_u, width()), origin.y()), QPointF(width(), origin.y()));
        p.setPen(QPen(axisRed, 1.0));
        p.drawLine(QPointF(qBound<double>(0, origin.x(), width()), origin.y()), QPointF(qBound<double>(0, mid_u, width()), origin.y()));
    }
    QFont f = font();
    f.setPointSizeF(qMax(6.5, f.pointSizeF() - 1));
    f.setStyleStrategy(QFont::NoSubpixelAntialias);
    p.setFont(f);
    // Grid numbers along the bottom and left, and each UDIM tile's number at its corner.
    const QColor numberInk = classic ? QColor(51, 51, 51) : theme_color("dim");
    const QColor tileInk = classic ? QColor(85, 85, 85) : theme_color("dim");
    p.setPen(numberInk);
    const QFontMetricsF fm(f);
    const double label_step = scale_ > 400 ? 0.1 : scale_ > 40 ? 1.0 : scale_ > 4 ? 10.0 : 100.0;
    auto num = [](double x) { return std::abs(x - std::round(x)) < 1e-6 ? QString::number(qRound64(x)) : QString::number(x, 'f', 1); };
    for (double u = std::ceil(lo.x() / label_step) * label_step; u <= hi.x(); u += label_step) {
        const double x = to_screen(QPointF(u, 0)).x();
        p.drawText(QPointF(x + 2, origin.y() - 2), num(u));
    }
    for (double v = std::ceil(lo.y() / label_step) * label_step; v <= hi.y(); v += label_step) {
        const double y = to_screen(QPointF(0, v)).y();
        p.drawText(QPointF(origin.x() + 2, y - 2), num(v));
    }
    if (scale_ > 60 && show_grid) {
        p.setPen(tileInk);
        for (int v = int(std::floor(lo.y())); v <= int(std::ceil(hi.y())); ++v)
            for (int u = int(std::floor(lo.x())); u <= int(std::ceil(hi.x())); ++u) {
                if (u < 0 || u > 9 || v < 0) continue;
                const QPointF at = to_screen(QPointF(u, v + 1));
                const QString tile = QString::number(1001 + u + 10 * v);
                p.drawText(at + QPointF(4, fm.ascent() + 2), tile);
            }
    }

    p.setRenderHint(QPainter::Antialiasing);
    auto am = active_maps();
    for (int mi = 0; mi < meshes_.size(); ++mi) {
        const UvMesh& m = meshes_[mi];
        // UV Distortion: each face's share of the UVs against its share of the surface. Red where the texture
        // stretches (less UV than surface), blue where it squeezes, white where it is even.
        auto uv_area = [&m](const UvMesh::Face& fc) {
            double a = 0;
            for (int k = 0; k < fc.maps.size(); ++k) {
                const QPointF p = m.maps[fc.maps[k]], q = m.maps[fc.maps[(k + 1) % fc.maps.size()]];
                a += p.x() * q.y() - q.x() * p.y();
            }
            return std::abs(a) * 0.5;
        };
        double uv_total = 0, surf_total = 0;
        if (show_distortion)
            for (const auto& fc : m.faces) {
                uv_total += uv_area(fc);
                surf_total += fc.area3d;
            }
        // Faces.
        for (const auto& fc : m.faces) {
            QPolygonF poly;
            for (int id : fc.maps) poly << to_screen(m.maps[id]);
            if (show_distortion && uv_total > 0 && surf_total > 0 && fc.area3d > 0) {
                const double r = std::log2(std::max(uv_area(fc) / uv_total, 1e-12) / (fc.area3d / surf_total));
                const double t = std::clamp(std::abs(r) / 2.0, 0.0, 1.0);
                const QColor c = r < 0 ? QColor(255, int(255 * (1 - t)), int(255 * (1 - t)), 150) : QColor(int(255 * (1 - t)), int(255 * (1 - t)), 255, 150);
                p.setPen(Qt::NoPen);
                p.setBrush(c);
                p.drawPolygon(poly);
            }
            // A UV shell picked whole shows as a block, the way faces do.
            bool sel = (mode_ == "face" && m.sel_faces.contains(fc.id)) || (mode_ == "shell" && !fc.maps.isEmpty() && std::all_of(fc.maps.begin(), fc.maps.end(), [&](int id) { return am.value(mi).contains(id); }));
            if (sel) {
                p.setPen(Qt::NoPen);
                p.setBrush(QColor(235, 140, 40, 130));
                p.drawPolygon(poly);
            } else if (shaded) {
                // Blue facing the viewer, red where the UVs are flipped, as the reference shades them.
                double twice = 0;
                for (int k = 0; k < fc.maps.size(); ++k) {
                    const QPointF a = m.maps[fc.maps[k]], b = m.maps[fc.maps[(k + 1) % fc.maps.size()]];
                    twice += a.x() * b.y() - b.x() * a.y();
                }
                p.setPen(Qt::NoPen);
                p.setBrush(twice < 0 ? QColor(200, 60, 60, 80) : QColor(60, 105, 180, 70));
                p.drawPolygon(poly);
            }
            p.setPen(QPen(classic ? QColor(208, 208, 208) : theme_color("dim"), 1));
            p.setBrush(Qt::NoBrush);
            p.drawPolygon(poly);
        }
        // Vertex mode: each UV as a dot, those of the selected vertices picked out.
        if (mode_ == "vertex") {
            p.setPen(Qt::NoPen);
            for (int i = 0; i < m.maps.size() && i < m.map_point.size(); ++i) {
                const bool on = m.sel_points.contains(m.map_point[i]);
                p.setBrush(on ? QColor(255, 160, 30) : QColor(170, 90, 200));
                p.drawEllipse(to_screen(m.maps[i]), on ? 3.5 : 2.5, on ? 3.5 : 2.5);
            }
        }
        // Where UVs split: thicker, as the reference's texture borders; with shell borders on, each shell's own colour.
        if (show_texture_borders || show_shell_borders) {
            QHash<int, int> shell_of;
            if (show_shell_borders)
                for (const auto& fc : m.faces)
                    for (int id : fc.maps) shell_of.insert(id, fc.shell);
            for (auto& b : m.borders) {
                QColor c(235, 235, 245);
                if (show_shell_borders) c = QColor::fromHsv((shell_of.value(b[0]) * 67) % 360, 200, 255);
                p.setPen(QPen(c, show_texture_borders ? 2 : 1.2));
                p.drawLine(to_screen(m.maps[b[0]]), to_screen(m.maps[b[1]]));
            }
        }
        if (mode_ == "edge") {
            p.setPen(QPen(QColor(255, 150, 30), 2.5));
            for (const auto& fc : m.faces)
                for (int k = 0; k < fc.edges.size(); ++k)
                    if (m.sel_edges.contains(fc.edges[k])) p.drawLine(to_screen(m.maps[fc.maps[k]]), to_screen(m.maps[fc.maps[(k + 1) % fc.maps.size()]]));
        }
        if (mode_ == "uv" || mode_ == "shell") {
            const QSet<int> s = am.value(mi);
            const QVector<float> weights = soft_weights_.value(m.path);
            const bool heat = soft_enabled_ && soft_false_color_ && soft_mode_ != "object" && weights.size() == m.maps.size();
            for (int i = 0; i < m.maps.size(); ++i) {
                const bool on = s.contains(i);
                const double w = heat ? std::clamp(double(weights.value(i)), 0.0, 1.0) : 0.0;
                p.setPen(Qt::NoPen);
                if (heat && w > 0.0) {
                    p.setBrush(soft_ramp_color(soft_color_curve_, w));
                    const double r = on ? 3.5 : (1.8 + 1.7 * w);
                    p.drawEllipse(to_screen(m.maps[i]), r, r);
                } else {
                    p.setBrush(on ? QColor(80, 240, 80) : QColor(190, 120, 230));
                    const double r = on ? 3 : 2;
                    p.drawEllipse(to_screen(m.maps[i]), r, r);
                }
            }
        } else if (mode_ != "object" && soft_enabled_ && soft_false_color_ && soft_mode_ != "object") {
            // The same false-colour falloff dots the viewport draws, so soft selection reads the same in every UV
            // component mode.
            const QVector<float> weights = soft_weights_.value(m.path);
            if (weights.size() == m.maps.size()) {
                p.setPen(Qt::NoPen);
                for (int i = 0; i < m.maps.size(); ++i) {
                    const double w = std::clamp(double(weights.value(i)), 0.0, 1.0);
                    if (w <= 0.0) continue;
                    p.setBrush(soft_ramp_color(soft_color_curve_, w));
                    const double r = 1.8 + 1.7 * w;
                    p.drawEllipse(to_screen(m.maps[i]), r, r);
                }
            }
        }
    }
    // The manipulator at the active pivot: the manual one, or the selection / UV-area preset. Object Mode hides the
    // on-canvas UV manipulator (and pivot marker) while toolkit and menu transforms still work on the whole UV set.
    QPointF c = pivot();
    if (mode_ != "object" && c.x() > -1e8 && tool_ != "select") {
        QPointF o = to_screen(c);
        p.setRenderHint(QPainter::Antialiasing);
        if (tool_ == "move") {
            p.setPen(QPen(QColor(230, 60, 60), 2));
            p.drawLine(o, o + QPointF(60, 0));
            p.setBrush(QColor(230, 60, 60));
            p.drawPolygon(QPolygonF({o + QPointF(66, 0), o + QPointF(56, -5), o + QPointF(56, 5)}));
            p.setPen(QPen(QColor(80, 220, 80), 2));
            p.drawLine(o, o + QPointF(0, -60));
            p.setBrush(QColor(80, 220, 80));
            p.drawPolygon(QPolygonF({o + QPointF(0, -66), o + QPointF(-5, -56), o + QPointF(5, -56)}));
            p.setPen(QPen(QColor(240, 220, 60), 1.5));
            p.setBrush(Qt::NoBrush);
            p.drawRect(QRectF(o.x() - 6, o.y() - 6, 12, 12));
        } else if (tool_ == "rotate") {
            p.setPen(QPen(QColor(80, 140, 240), 2));
            p.setBrush(Qt::NoBrush);
            p.drawEllipse(o, 50, 50);
        } else if (tool_ == "scale") {
            p.setPen(QPen(QColor(230, 60, 60), 2));
            p.drawLine(o, o + QPointF(60, 0));
            p.fillRect(QRectF(o.x() + 56, o.y() - 4, 8, 8), QColor(230, 60, 60));
            p.setPen(QPen(QColor(80, 220, 80), 2));
            p.drawLine(o, o + QPointF(0, -60));
            p.fillRect(QRectF(o.x() - 4, o.y() - 64, 8, 8), QColor(80, 220, 80));
            p.fillRect(QRectF(o.x() - 6, o.y() - 6, 12, 12), QColor(240, 220, 60));
        }
    }
    if (tool_ == "lattice" && !lat_box_.isNull() && lat_pts_.size() == lat_n_ * lat_n_) {
        p.setRenderHint(QPainter::Antialiasing);
        p.setPen(QPen(QColor(160, 90, 230), 1.5));
        for (int j = 0; j < lat_n_; ++j)
            for (int i = 0; i < lat_n_; ++i) {
                const QPointF a = to_screen(lat_pts_[j * lat_n_ + i]);
                if (i + 1 < lat_n_) p.drawLine(a, to_screen(lat_pts_[j * lat_n_ + i + 1]));
                if (j + 1 < lat_n_) p.drawLine(a, to_screen(lat_pts_[(j + 1) * lat_n_ + i]));
            }
        p.setBrush(QColor(160, 90, 230));
        for (const QPointF& q : lat_pts_) p.drawRect(QRectF(to_screen(q) - QPointF(3, 3), QSizeF(6, 6)));
    }
    if (has_pivot && mode_ != "object") {
        // The Transform section's own pivot, highlighted while Edit Pivot is active.
        const QPointF o = to_screen(pivot_uv);
        p.setRenderHint(QPainter::Antialiasing);
        p.setPen(QPen(editing_pivot ? QColor(255, 120, 40) : QColor(250, 200, 60), editing_pivot ? 2.0 : 1.5));
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(o, editing_pivot ? 7 : 5, editing_pivot ? 7 : 5);
        p.drawLine(o + QPointF(-9, 0), o + QPointF(9, 0));
        p.drawLine(o + QPointF(0, -9), o + QPointF(0, 9));
    }
    if (b_held_ && !is_brush()) {
        // B held: the UV falloff radius, drawn at the selection centre (or the cursor when nothing is selected).
        QPointF c = selection_center();
        if (c.x() < -1e8) c = hover_.x() > -1e8 ? to_uv(hover_) : display_center();
        const QPointF o = to_screen(c);
        const double r = std::max(1.0, soft_radius_ * scale_);
        p.setRenderHint(QPainter::Antialiasing);
        p.setPen(QPen(QColor(255, 255, 80), 1.5));
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(o, r, r);
        const QString label = QString("UV Soft Select: %1").arg(soft_radius_, 0, 'f', 4);
        QFont gf = font();
        gf.setPointSizeF(qMax(7.0, gf.pointSizeF()));
        p.setFont(gf);
        const QFontMetricsF gfm(gf);
        const QSizeF ls = QSizeF(gfm.horizontalAdvance(label) + 8, gfm.height() + 2);
        QPointF at(o.x() + r * 0.707 + 6, o.y() - r * 0.707 - ls.height() - 4);
        at.setX(std::clamp(at.x(), 4.0, std::max(4.0, width() - ls.width() - 4)));
        at.setY(std::clamp(at.y(), 4.0, std::max(4.0, height() - ls.height() - 4)));
        QColor hudBg = classic ? QColor(30, 30, 30, 210) : theme_color("menu");
        if (!classic) hudBg.setAlpha(220);
        p.fillRect(QRectF(at, ls), hudBg);
        p.setPen(classic ? QColor(255, 255, 80) : palette().color(QPalette::BrightText));
        p.drawText(QRectF(at, ls), Qt::AlignCenter, label);
    }
    if (is_brush() && rect().contains(hover_.toPoint())) {
        // The brush: its reach, and a dot where it presses.
        p.setRenderHint(QPainter::Antialiasing);
        p.setPen(QPen(QColor(250, 120, 40), 1.5));
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(hover_, brush_px_, brush_px_);
        p.drawEllipse(hover_, 1.5, 1.5);
    }
    if (drag_ == Mode::Marquee) {
        p.setPen(QPen(classic ? QColor(230, 230, 230) : theme_color("hi"), 1, Qt::DashLine));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(press_, last_).normalized());
    }
    if (show_uv_stats && !meshes_.isEmpty()) {
        int shells = 0, uvs = 0, faces = 0, picked = 0;
        for (const UvMesh& m : meshes_) {
            QSet<int> ids;
            for (const auto& fc : m.faces) ids.insert(fc.shell);
            shells += ids.size();
            uvs += m.maps.size();
            faces += m.faces.size();
            picked += uv_sel_.value(m.path).size();
        }
        const QString line = QString("UV Shells: %1   UVs: %2   Faces: %3   Selected UVs: %4").arg(shells).arg(uvs).arg(faces).arg(picked);
        p.setFont(f);
        p.setPen(classic ? QColor(110, 110, 110) : theme_color("dim"));
        const int tw = int(QFontMetricsF(f).horizontalAdvance(line));
        p.drawText(QPointF(qMax(6, width() - tw - 8), height() - 8), line);
    }
    if (show_uv_position && rect().contains(hover_.toPoint())) {
        const QPointF uv = to_uv(hover_);
        p.setFont(f);
        p.setPen(classic ? QColor(60, 60, 60) : palette().color(QPalette::Text));
        p.drawText(QPointF(8, height() - 8), QString("U: %1  V: %2").arg(uv.x(), 0, 'f', 3).arg(uv.y(), 0, 'f', 3));
    }
    if (meshes_.isEmpty()) {
        p.setPen(classic ? QColor(170, 170, 170) : theme_color("dim"));
        p.drawText(rect(), Qt::AlignCenter, "Select a mesh to see its UVs.");
    }
}

int UvCanvas::handle_at(QPointF pos) const {
    // Object Mode has no on-canvas manipulator handles to hit.
    if (mode_ == "object") return -1;
    QPointF c = pivot();
    if (c.x() < -1e8 || tool_ == "select") return -1;
    QPointF o = to_screen(c);
    QPointF d = pos - o;
    if (tool_ == "rotate") return std::abs(std::hypot(d.x(), d.y()) - 50) < 8 || std::hypot(d.x(), d.y()) < 50 ? 3 : -1;
    if (std::abs(d.x()) < 8 && std::abs(d.y()) < 8) return 3;
    if (d.x() > 4 && d.x() < 70 && std::abs(d.y()) < 7) return 1;
    if (-d.y() > 4 && -d.y() < 70 && std::abs(d.x()) < 7) return 2;
    return -1;
}

static bool inside(const QPolygonF& poly, QPointF p) {
    return poly.containsPoint(p, Qt::OddEvenFill);
}

static double seg_dist(QPointF p, QPointF a, QPointF b) {
    QPointF ab = b - a;
    double l2 = ab.x() * ab.x() + ab.y() * ab.y();
    double t = l2 < 1e-12 ? 0 : qBound(0.0, QPointF::dotProduct(p - a, ab) / l2, 1.0);
    QPointF q = a + ab * t;
    return std::hypot(p.x() - q.x(), p.y() - q.y());
}

void UvCanvas::pick(QPointF pos, QPointF to, bool rect, Qt::KeyboardModifiers mods) {
    bool shift = mods & Qt::ShiftModifier, ctrl = mods & Qt::ControlModifier;
    QRectF r = QRectF(pos, to).normalized();
    if (mode_ == "object") {
        // Object mode picks meshes by their UV faces; a click on nothing keeps the meshes shown, as the reference's.
        QJsonArray names;
        for (const UvMesh& m : meshes_) {
            bool hit = false;
            for (const auto& fc : m.faces) {
                QPolygonF poly;
                for (int id : fc.maps) poly << to_screen(m.maps[id]);
                if (rect ? r.intersects(poly.boundingRect()) : inside(poly, pos)) {
                    hit = true;
                    break;
                }
            }
            if (hit) names.append(m.path);
        }
        if (names.isEmpty()) return;
        QJsonObject call{{"args", names}};
        if (ctrl && shift) call["add"] = true;
        else if (ctrl) call["deselect"] = true;
        else if (shift) call["toggle"] = true;
        exec("select", call);
        return;
    }
    if (mode_ == "uv" || mode_ == "shell") {
        QHash<QString, QSet<int>> hit;
        for (const UvMesh& m : meshes_) {
            if (mode_ == "uv") {
                int best = -1;
                double bd = 8;
                for (int i = 0; i < m.maps.size(); ++i) {
                    QPointF s = to_screen(m.maps[i]);
                    if (rect) {
                        if (r.contains(s)) hit[m.path].insert(i);
                    } else {
                        double d = std::hypot(s.x() - pos.x(), s.y() - pos.y());
                        if (d < bd) bd = d, best = i;
                    }
                }
                if (best >= 0) hit[m.path] = {best};
            } else {
                QSet<int> shells;
                for (const auto& fc : m.faces) {
                    QPolygonF poly;
                    for (int id : fc.maps) poly << to_screen(m.maps[id]);
                    if (rect ? r.intersects(poly.boundingRect()) : inside(poly, pos)) shells.insert(fc.shell);
                }
                for (const auto& fc : m.faces)
                    if (shells.contains(fc.shell))
                        for (int id : fc.maps) hit[m.path].insert(id);
            }
        }
        // A single click on UV takes the nearest across meshes only, replacing the old (and its edited pivot).
        if (!shift && !ctrl) {
            uv_sel_.clear();
            has_pivot = false;
        }
        if (hit.isEmpty()) {
            // A click on nothing keeps the object selection as the reference's does, but drops the local UV pick and
            // any edited pivot, so an external clear or empty click never leaves a stale pivot.
            if (!shift && !ctrl) {
                uv_sel_.clear();
                has_pivot = false;
                pivot_drag_ = false;
            }
        }
        for (auto it = hit.begin(); it != hit.end(); ++it) {
            QSet<int>& s = uv_sel_[it.key()];
            for (int id : it.value()) {
                if (ctrl) s.remove(id);
                else if (shift && !ctrl && !rect && s.contains(id)) s.remove(id);
                else s.insert(id);
            }
        }
        sync_pivot_to_selection();
        update();
        emit picked();
        return;
    }
    // Faces, edges and vertices are the scene's selection.
    QJsonArray names;
    for (const UvMesh& m : meshes_) {
        QList<int> ids;
        if (mode_ == "vertex") {
            // The vertex a UV belongs to: the nearest UV point, or those in the box.
            int best = -1;
            double bd = 8;
            for (int i = 0; i < m.maps.size() && i < m.map_point.size(); ++i) {
                const QPointF sp = to_screen(m.maps[i]);
                if (rect) {
                    if (r.contains(sp) && !ids.contains(m.map_point[i])) ids << m.map_point[i];
                } else if (const double d = std::hypot(sp.x() - pos.x(), sp.y() - pos.y()); d < bd) {
                    bd = d;
                    best = m.map_point[i];
                }
            }
            if (best >= 0) ids = {best};
        } else if (mode_ == "face") {
            for (const auto& fc : m.faces) {
                QPolygonF poly;
                for (int id : fc.maps) poly << to_screen(m.maps[id]);
                if (rect ? r.contains(poly.boundingRect().center()) : inside(poly, pos)) ids << fc.id;
            }
            if (!rect && ids.size() > 1) ids = {ids.last()};
        } else {
            int best = -1;
            double bd = 7;
            for (const auto& fc : m.faces)
                for (int k = 0; k < fc.edges.size(); ++k) {
                    QPointF a = to_screen(m.maps[fc.maps[k]]), b = to_screen(m.maps[fc.maps[(k + 1) % fc.maps.size()]]);
                    if (rect) {
                        if (r.contains((a + b) / 2) && !ids.contains(fc.edges[k])) ids << fc.edges[k];
                    } else {
                        double d = seg_dist(pos, a, b);
                        if (d < bd) bd = d, best = fc.edges[k];
                    }
                }
            if (best >= 0) ids = {best};
        }
        for (const QString& run : id_runs(ids)) names.append(QString("%1.%2[%3]").arg(m.path, mode_ == "face" ? "f" : mode_ == "vertex" ? "vtx" : "e", run));
        if (!rect && ids.size() == 1) {
            pick_hist_.append(Pick{m.path, mode_, ids.first()});
            while (pick_hist_.size() > 2) pick_hist_.removeFirst();
        }
    }
    QJsonObject call{{"args", names}};
    if (ctrl && shift) call["add"] = true;
    else if (ctrl) call["deselect"] = true;
    else if (shift) call["toggle"] = true;
    if (names.isEmpty()) {
        if (shift || ctrl) return;
        // Nothing hit: keep the objects, drop the components and the edited pivot.
        uv_sel_.clear();
        has_pivot = false;
        QJsonArray objs;
        for (const UvMesh& m : meshes_) objs.append(m.path);
        exec("select", QJsonObject{{"args", objs}});
        exec("selectMode", QJsonObject{{"args", QJsonArray{mode_}}});
        return;
    }
    // Replacing a face/edge/vertex selection drops a manual pivot from the previous selection.
    if (!shift && !ctrl) {
        has_pivot = false;
        pivot_drag_ = false;
    }
    exec("select", call);
    sync_pivot_to_selection();
}

void UvCanvas::mousePressEvent(QMouseEvent* e) {
    setFocus(Qt::MouseFocusReason);
    press_ = last_ = e->position();
    bool alt = e->modifiers() & Qt::AltModifier;
    if (alt && e->button() == Qt::MiddleButton) {
        remember_view();
        drag_ = Mode::Pan;
        return;
    }
    if (alt && e->button() == Qt::RightButton) {
        remember_view();
        drag_ = Mode::Zoom;
        return;
    }
    if (e->button() == Qt::RightButton) {
        mode_menu(e->globalPosition().toPoint(), e->modifiers());
        return;
    }
    if (b_held_ && !is_brush() && (e->button() == Qt::LeftButton || e->button() == Qt::MiddleButton)) {
        // B held: drag sizes the UV soft-selection radius, with no edit of the UVs.
        b_dragged_ = true;
        drag_ = Mode::SoftSize;
        soft_drag_start_ = e->position();
        soft_drag_start_radius_ = ask("softSelect", QJsonObject{{"query", true}, {"queried", QJsonArray{"softSelectUVDistance"}}}).toDouble(soft_radius_);
        soft_drag_start_radius_ = std::max(soft_drag_start_radius_, 1e-4);
        hover_ = e->position();
        update();
        return;
    }
    if (e->button() == Qt::LeftButton && editing_pivot && mode_ != "object") {
        pivot_uv = snap_pivot(e->position());
        has_pivot = true;
        pivot_sel_key_ = selection_key();
        pivot_drag_ = true;
        update();
        emit pivotChanged();
        return;
    }
    if (e->button() == Qt::LeftButton && tool_ == "lattice") {
        if (lat_box_.isNull()) lattice_reset();
        lat_drag_ = -1;
        double best = 9;
        for (int k = 0; k < lat_pts_.size(); ++k) {
            const double d = QLineF(to_screen(lat_pts_[k]), e->position()).length();
            if (d < best) best = d, lat_drag_ = k;
        }
        if (lat_drag_ >= 0) {
            drag_ = Mode::Lattice;
            drag_targets_ = targets();
            applied_ = false;
        } else {
            drag_ = Mode::Marquee;
        }
        return;
    }
    if (e->button() == Qt::LeftButton && is_brush()) {
        // B held: drag to size the brush. Otherwise a stroke.
        if (b_held_) {
            b_dragged_ = true;
            drag_ = Mode::BrushSize;
            return;
        }
        drag_ = Mode::Brush;
        pin_erase_ = tool_ == "brush:pin" && (e->modifiers() & (Qt::ControlModifier | Qt::AltModifier));
        stroke_ = QJsonArray();
        const QPointF uv = to_uv(e->position());
        stroke_ << uv.x() << uv.y() << 0.0 << 0.0;
        applied_ = false;
        brush_apply(false);
        return;
    }
    if (e->button() == Qt::LeftButton && (tool_ == "lasso" || tool_ == "window" || tool_ == "tweak" || tool_ == "cut" || tool_ == "sew" || tool_ == "path" || tool_ == "smooth")) {
        tool_press(e);
        return;
    }
    if (e->button() == Qt::LeftButton || e->button() == Qt::MiddleButton) {
        int h = handle_at(e->position());
        bool mid = e->button() == Qt::MiddleButton;
        if (mode_ != "object" && (h >= 0 || mid) && tool_ != "select" && !active_maps().isEmpty()) {
            drag_ = Mode::Drag;
            handle_ = mid ? (h > 0 ? h : 3) : h;
            pivot_ = pivot();
            pivot_at_press_ = pivot_;
            applied_ = false;
            drag_targets_ = targets();
            // Step Snap from each tool's context: the drag moves, turns or scales in increments of its snap value.
            move_snap_on_ = false;
            move_snap_value_ = 0.0;
            rotate_snap_on_ = false;
            rotate_snap_value_ = 0.0;
            scale_snap_on_ = false;
            scale_snap_value_ = 0.0;
            auto read_snap = [](const char* ctx, const double fallback, bool& on, double& value) {
                const QString name = QString::fromLatin1(ctx);
                const QJsonValue onv = ask(name, QJsonObject{{"args", QJsonArray{name}}, {"query", true}, {"queried", QJsonArray{"snap"}}});
                const QJsonValue val = ask(name, QJsonObject{{"args", QJsonArray{name}}, {"query", true}, {"queried", QJsonArray{"snapValue"}}});
                on = onv.isBool() ? onv.toBool() : (onv.isDouble() && onv.toDouble() != 0.0);
                value = val.isDouble() ? val.toDouble() : fallback;
            };
            if (tool_ == "move" || tool_ == "tweak") read_snap("texMoveContext", 0.10, move_snap_on_, move_snap_value_);
            else if (tool_ == "rotate") read_snap("texRotateContext", 15.0, rotate_snap_on_, rotate_snap_value_);
            else if (tool_ == "scale") read_snap("texScaleContext", 1.0, scale_snap_on_, scale_snap_value_);
            // The selected UV nearest the press is the point grid and vertex snapping move to the target.
            drag_anchor_valid_ = false;
            double best = 1e30;
            const auto am = active_maps();
            for (int mi = 0; mi < meshes_.size(); ++mi)
                for (int id : am.value(mi)) {
                    const QPointF uv = meshes_[mi].maps[id];
                    const double d = QLineF(to_screen(uv), e->position()).length();
                    if (d < best) { best = d; drag_anchor_uv_ = uv; drag_anchor_valid_ = true; }
                }
            return;
        }
        if (e->button() == Qt::LeftButton) drag_ = Mode::Marquee;
    }
}

void UvCanvas::drag_to(QPointF pos, bool final) {
    if (applied_) aztek_retract();
    applied_ = false;
    QJsonObject call{{"args", drag_targets_}};
    QPointF d = to_uv(pos) - to_uv(press_);
    double px = pos.x() - press_.x();
    if (tool_ == "move" || tool_ == "tweak") {
        // Key-held snapping, as in the viewport: X snaps the moved point to the grid, V to another UV vertex.
        if ((x_held_ || v_held_) && drag_anchor_valid_) {
            const QPointF target = drag_anchor_uv_ + d;
            if (x_held_) {
                const double step = grid_step();
                const QPointF snapped(std::round(target.x() / step) * step, std::round(target.y() / step) * step);
                d += snapped - target;
            } else {
                const auto am = active_maps();
                double best = 16.0 / scale_;
                QPointF hit;
                bool got = false;
                for (int mi = 0; mi < meshes_.size(); ++mi)
                    for (int i = 0; i < meshes_[mi].maps.size(); ++i) {
                        if (am.value(mi).contains(i)) continue;
                        const double dist = QLineF(meshes_[mi].maps[i], target).length();
                        if (dist < best) { best = dist; hit = meshes_[mi].maps[i]; got = true; }
                    }
                if (got) d += hit - target;
            }
        }
        if (handle_ == 1) d.setY(0);
        if (handle_ == 2) d.setX(0);
        if (move_snap_on_ && move_snap_value_ > 0) {
            const double s = move_snap_value_;
            d.setX(std::round(d.x() / s) * s);
            d.setY(std::round(d.y() / s) * s);
        }
        // A placed pivot moves with the selection when the selection is moved.
        if (has_pivot) {
            pivot_uv = pivot_at_press_ + d;
            emit pivotChanged();
            update();
        }
        if (std::abs(d.x()) < 1e-9 && std::abs(d.y()) < 1e-9) return;
        call["u"] = d.x();
        call["v"] = d.y();
    } else if (tool_ == "rotate") {
        double a = -px * 0.5;
        if (rotate_snap_on_ && rotate_snap_value_ > 0.0) {
            const double st = rotate_snap_value_;
            a = std::round(a / st) * st;
        }
        if (std::abs(a) < 1e-9) return;
        call["angle"] = a;
        call["pivotU"] = pivot_.x();
        call["pivotV"] = pivot_.y();
    } else if (tool_ == "scale") {
        // Screen x drives the U scale and screen up (-y) drives V, so each axis follows its own mouse movement.
        const double py = pos.y() - press_.y();
        auto axis_scale = [this](double mouse) {
            double s = std::exp(mouse * 0.01);
            if (scale_snap_on_ && scale_snap_value_ > 0.0) {
                // The reference scale manip snaps the additive scale delta (factor - 1), so the identity stays 1.0
                // even when the step does not divide 1 (e.g. step 2 at 0 or 1 px).
                const double st = scale_snap_value_;
                const double delta = std::floor((s - 1.0) / st + 0.5) * st;
                s = 1.0 + delta;
                if (std::abs(s) < 1e-9) s = 1.0;
            }
            return s;
        };
        const double su = handle_ == 2 ? 1.0 : axis_scale(px);
        const double sv = handle_ == 1 ? 1.0 : axis_scale(-py);
        if (std::abs(su - 1.0) < 1e-12 && std::abs(sv - 1.0) < 1e-12) return;
        call["scaleU"] = su;
        call["scaleV"] = sv;
        call["pivotU"] = pivot_.x();
        call["pivotV"] = pivot_.y();
    }
    QJsonValue r = final ? exec("polyEditUV", call) : exec_quiet("polyEditUV", call);
    applied_ = !final && !r.isUndefined();
    if (!final) {
        // Show the preview now rather than at the next poll.
        Host::get()->poke();
    }
}

// The stroke so far run as one brush command: the last preview taken back first, so a stroke is one undo.
void UvCanvas::brush_apply(bool final) {
    if (applied_) aztek_retract();
    applied_ = false;
    QJsonArray meshes;
    for (const UvMesh& m : meshes_) meshes.append(m.path);
    if (meshes.isEmpty() || stroke_.isEmpty()) return;
    const QString brushMode = (tool_ == "brush:pin" && pin_erase_) ? QString("unpin") : tool_.mid(6);
    const QJsonObject call{{"args", meshes}, {"mode", brushMode}, {"radius", brush_px_ / scale_}, {"strength", brush_strength_}, {"samples", stroke_}};
    QJsonValue r = final ? exec("texBrushUVs", call) : exec_quiet("texBrushUVs", call);
    applied_ = !final && !r.isUndefined();
    Host::get()->poke();
}

void UvCanvas::keyReleaseEvent(QKeyEvent* e) {
    if (e->key() == Qt::Key_B && !e->isAutoRepeat() && b_held_) {
        const bool dragged = b_dragged_;
        b_held_ = false;
        b_dragged_ = false;
        if (drag_ == Mode::SoftSize || drag_ == Mode::BrushSize) drag_ = Mode::None;
        // A tap toggles soft selection, matching the viewport's B tap; a drag sized the brush or UV radius and does not.
        if (!dragged && soft_b_ctx_) {
            const bool on = ask("softSelect", QJsonObject{{"query", true}, {"queried", QJsonArray{"softSelectEnabled"}}}).toInt() != 0;
            exec("softSelect", QJsonObject{{"softSelectEnabled", on ? 0 : 1}});
            refresh_soft();
            emit softSelectionChanged();
        }
        soft_b_ctx_ = false;
        update();
        return;
    }
    if (e->key() == Qt::Key_B && !e->isAutoRepeat()) b_held_ = false;
    if (e->key() == Qt::Key_X && !e->isAutoRepeat()) x_held_ = false;
    if (e->key() == Qt::Key_V && !e->isAutoRepeat()) v_held_ = false;
    if (e->key() == Qt::Key_J && !e->isAutoRepeat() && j_held_) {
        j_held_ = false;
        emit stepSnapReleaseRequested();
        return;
    }
    QWidget::keyReleaseEvent(e);
}

void UvCanvas::focusOutEvent(QFocusEvent* e) {
    if (j_held_) {
        j_held_ = false;
        emit stepSnapReleaseRequested();
    }
    b_held_ = x_held_ = v_held_ = false;
    b_dragged_ = false;
    soft_b_ctx_ = false;
    if (drag_ == Mode::SoftSize || drag_ == Mode::BrushSize) drag_ = Mode::None;
    update();
    QWidget::focusOutEvent(e);
}

void UvCanvas::leaveEvent(QEvent* e) {
    hover_ = QPointF(-1e18, -1e18);
    update();
    QWidget::leaveEvent(e);
}

void UvCanvas::mouseMoveEvent(QMouseEvent* e) {
    QPointF pos = e->position();
    hover_ = pos;
    if (show_uv_position || b_held_) update();
    if (pivot_drag_) {
        pivot_uv = snap_pivot(pos);
        has_pivot = true;
        hover_ = pos;
        update();
        last_ = pos;
        return;
    }
    QPointF d = pos - last_;
    switch (drag_) {
    case Mode::Pan:
        center_ -= QPointF(d.x() / scale_, -d.y() / scale_);
        update();
        break;
    case Mode::Zoom: {
        double f = std::exp((d.x() - d.y()) * 0.01);
        scale_ = qBound(5.0, scale_ * f, 1e6);
        update();
        break;
    }
    case Mode::Marquee: update(); break;
    case Mode::Lasso:
        if (lasso_.isEmpty() || QLineF(lasso_.last(), pos).length() > 2) lasso_ << pos;
        update();
        break;
    case Mode::Drag: drag_to(pos, false); break;
    case Mode::Lattice:
        if (lat_drag_ >= 0 && lat_drag_ < lat_pts_.size()) {
            lat_pts_[lat_drag_] = to_uv(pos);
            lattice_apply(false);
            update();
        }
        break;
    case Mode::BrushSize:
        brush_px_ = qBound(4.0, brush_px_ + d.x(), 600.0);
        update();
        break;
    case Mode::SoftSize: {
        const double next = std::max(1e-4, soft_drag_start_radius_ + (pos.x() - soft_drag_start_.x()) / scale_);
        exec_quiet("softSelect", QJsonObject{{"softSelectUVDistance", next}});
        soft_radius_ = next;
        refresh_soft();
        emit softSelectionChanged();
        update();
        break;
    }
    case Mode::Brush: {
        if (QLineF(last_, pos).length() < 2) return;
        const QPointF uv = to_uv(pos), was = to_uv(last_);
        stroke_ << uv.x() << uv.y() << uv.x() - was.x() << uv.y() - was.y();
        brush_apply(false);
        break;
    }
    default: break;
    }
    if (is_brush()) {
        hover_ = pos;
        update();
    }
    last_ = pos;
}

void UvCanvas::mouseReleaseEvent(QMouseEvent* e) {
    if (pivot_drag_) {
        pivot_drag_ = false;
        pivot_uv = snap_pivot(e->position());
        has_pivot = true;
        pivot_sel_key_ = selection_key();
        emit pivotChanged();
        update();
        return;
    }
    if (drag_ == Mode::Lasso) {
        pick_lasso(e->modifiers());
    } else if (drag_ == Mode::Marquee) {
        bool rect = QLineF(press_, e->position()).length() > 4;
        pick(press_, e->position(), rect, e->modifiers());
        if (tool_ == "lattice") lattice_reset();
    } else if (drag_ == Mode::Lattice) {
        lattice_apply(true);
        lat_drag_ = -1;
        // The next drag starts from a fresh lattice over where the UVs are now.
        QTimer::singleShot(150, this, [this] { lattice_reset(); update(); });
    } else if (drag_ == Mode::Brush) {
        brush_apply(true);
        stroke_ = QJsonArray();
        pin_erase_ = false;
    } else if (drag_ == Mode::Drag) {
        if (applied_) {
            aztek_retract();
            applied_ = false;
            drag_to(e->position(), true);
            // Pixel Snap: the moved UVs onto the image's pixel corners.
            if (pixel_snap && !image_.isNull() && !drag_targets_.isEmpty())
                exec("texMatchGrid", QJsonObject{{"args", drag_targets_}, {"gridU", image_.width()}, {"gridV", image_.height()}});
        }
    } else if (drag_ == Mode::SoftSize) {
        exec("softSelect", QJsonObject{{"softSelectUVDistance", soft_radius_}});
        refresh_soft();
        emit softSelectionChanged();
    }
    drag_ = Mode::None;
    update();
}

void UvCanvas::wheelEvent(QWheelEvent* e) {
    remember_view();
    QPointF at = e->position();
    QPointF before = to_uv(at);
    scale_ = qBound(5.0, scale_ * std::exp(e->angleDelta().y() / 120.0 * 0.15), 1e6);
    QPointF after = to_uv(at);
    center_ += before - after;
    update();
}

// Double-click: the edge loop through the edge, as in the views. Shift+double-click: the loop or the shorter way
// between the last two edges or faces clicked on one mesh.
void UvCanvas::mouseDoubleClickEvent(QMouseEvent* e) {
    if (e->button() != Qt::LeftButton || (e->modifiers() & Qt::AltModifier)) return QWidget::mouseDoubleClickEvent(e);
    if (mode_ != "edge" && mode_ != "face") return;
    if ((e->modifiers() & Qt::ShiftModifier) && pick_hist_.size() == 2) {
        const Pick &a = pick_hist_[0], &b = pick_hist_[1];
        if (a.mesh == b.mesh && a.kind == b.kind && a.id != b.id) {
            exec("selectPathBetween", QJsonObject{{"args", QJsonArray{a.mesh}}, {"from", a.id}, {"to", b.id}, {"kind", a.kind}});
            return;
        }
    }
    if (mode_ == "edge") exec("selectLoop");
}

void UvCanvas::keyPressEvent(QKeyEvent* e) {
    // Undo and redo here too: the editor is a window of its own, out of the main window's shortcuts' reach.
    const bool ctrl = e->modifiers() & Qt::ControlModifier, shift = e->modifiers() & Qt::ShiftModifier;
    if ((e->key() == Qt::Key_Z && ctrl && shift) || (e->key() == Qt::Key_Y && ctrl)) {
        exec("redo");
        return;
    }
    if (e->key() == Qt::Key_Z && (ctrl || e->modifiers() == Qt::NoModifier)) {
        exec("undo");
        return;
    }
    if (ctrl && shift && e->key() == Qt::Key_A) {
        select_all_uvs(false);
        return;
    }
    if (ctrl && shift && e->key() == Qt::Key_I) {
        select_all_uvs(true);
        return;
    }
    if (!(e->modifiers() & (Qt::ControlModifier | Qt::AltModifier | Qt::MetaModifier))) {
        if (e->key() == Qt::Key_Up) { emit nudgeRequested(0, 1); return; }
        if (e->key() == Qt::Key_Down) { emit nudgeRequested(0, -1); return; }
        if (e->key() == Qt::Key_Left) { emit nudgeRequested(-1, 0); return; }
        if (e->key() == Qt::Key_Right) { emit nudgeRequested(1, 0); return; }
    }
    if (e->key() == Qt::Key_B && !e->isAutoRepeat()) {
        const bool plain = !(e->modifiers() & (Qt::ControlModifier | Qt::AltModifier | Qt::MetaModifier | Qt::ShiftModifier));
        soft_b_ctx_ = plain;
        if (plain) {
            b_held_ = true;
            b_dragged_ = false;
            soft_drag_start_radius_ = ask("softSelect", QJsonObject{{"query", true}, {"queried", QJsonArray{"softSelectUVDistance"}}}).toDouble(soft_radius_);
            if (hover_.x() > -1e8) soft_drag_start_ = hover_;
            update();
        }
        return;
    }
    if (e->key() == Qt::Key_X && !e->isAutoRepeat()) {
        x_held_ = true;
        return;
    }
    if (e->key() == Qt::Key_V && !e->isAutoRepeat()) {
        v_held_ = true;
        return;
    }
    if ((e->key() == Qt::Key_D || e->key() == Qt::Key_Insert) && !e->isAutoRepeat()) {
        // Edit Pivot on and off, as the reference's D and Insert keys. Leaving it leaves the pivot where it was put.
        if (mode_ == "object") {
            set_editing_pivot(false);
            return;
        }
        set_editing_pivot(!editing_pivot);
        return;
    }
    if (e->key() == Qt::Key_J && !e->isAutoRepeat() &&
        !(e->modifiers() & (Qt::ControlModifier | Qt::AltModifier | Qt::MetaModifier | Qt::ShiftModifier))) {
        // J is hold-to-snap: pressed holds Step Snap on for Move, Rotate and Scale; releasing puts it back.
        if (!j_held_) {
            j_held_ = true;
            emit stepSnapPressRequested();
        }
        return;
    }
    switch (e->key()) {
    case Qt::Key_4: shaded = false; update(); return;
    case Qt::Key_5: shaded = true; update(); return;
    case Qt::Key_6: show_image = !show_image; update(); return;
    case Qt::Key_7: show_distortion = !show_distortion; update(); return;
    case Qt::Key_8: show_shell_borders = !show_shell_borders; update(); return;
    case Qt::Key_9: show_texture_borders = !show_texture_borders; update(); return;
    case Qt::Key_F: frame(true); return;
    case Qt::Key_A: frame(false); return;
    case Qt::Key_Q: set_tool("select"); return;
    case Qt::Key_W: set_tool("move"); return;
    case Qt::Key_E: set_tool("rotate"); return;
    case Qt::Key_R: set_tool("scale"); return;
    case Qt::Key_F8: set_mode(mode_ == "object" ? "uv" : "object"); return;
    case Qt::Key_F9: set_mode("vertex"); return;
    case Qt::Key_F10: set_mode("edge"); return;
    case Qt::Key_F11: set_mode("face"); return;
    case Qt::Key_F12: set_mode((e->modifiers() & (Qt::AltModifier | Qt::ShiftModifier)) ? "shell" : "uv"); return;
    default: QWidget::keyPressEvent(e);
    }
}

void UvCanvas::contextMenuEvent(QContextMenuEvent* e) {
    // From the mouse it came up on the press already (mode_menu); this is the keyboard's.
    if (e->reason() == QContextMenuEvent::Mouse || (e->modifiers() & Qt::AltModifier)) return;
    mode_menu(e->globalPos());
}

// The menu bar's menus as marking menu items: each action, its submenus, ticks and separators as they are.
static QList<MarkItem> mark_items(QMenu* menu) {
    QList<MarkItem> out;
    bool rule = false;
    for (QAction* a : menu->actions()) {
        if (a->isSeparator()) {
            rule = !out.isEmpty();
            continue;
        }
        if (!a->isVisible()) continue;
        if (a->property("section").toBool()) {
            MarkItem m;
            m.label = a->text().remove('&');
            m.section = true;
            m.enabled = false;
            m.tip = a->toolTip();
            out.append(m);
            rule = false;
            continue;
        }
        MarkItem m;
        m.label = a->text().remove('&');
        m.enabled = a->isEnabled();
        m.checkable = a->isCheckable();
        m.checked = a->isChecked();
        m.icon = a->icon();
        m.tip = !a->toolTip().isEmpty() ? a->toolTip() : a->statusTip();
        if (!m.enabled && m.tip.isEmpty()) m.tip = QStringLiteral("Not implemented yet");
        m.separator = rule;
        rule = false;
        if (a->property("optionBox").toBool()) {
            m.optionBox = true;
            const bool optionOn = a->property("optionEnabled").toBool();
            auto fn = optionOn ? uv_menu_option_action(a) : std::function<void()>{};
            if (optionOn && fn) {
                m.option = [fn, keep = QPointer<QAction>(a)] {
                    if (keep || fn) fn();
                };
                m.optionEnabled = true;
            } else {
                m.optionEnabled = false;
                m.optionTip = QStringLiteral("Not implemented yet");
            }
        }
        if (QMenu* sub = a->menu()) {
            emit sub->aboutToShow();
            m.sub = mark_items(sub);
        } else {
            QPointer<QAction> keep(a);
            m.fn = [keep] {
                if (keep) keep->trigger();
            };
        }
        out.append(m);
    }
    return out;
}

// The right button's marking menus, up as the button goes down so a press-drag-release picks, as the reference's
// (#113). Right: the component types round the cursor, Object Mode with them (#99), the editor's menus below.
// Shift+right: the selection mode's marking menu (Edge, UV, Face, Vertex, Shell).
// Ctrl+right: selection conversion, constraints and Select By Type. Ctrl+Shift+right: symmetry and constraints.
void UvCanvas::mode_menu(QPoint global, Qt::KeyboardModifiers mods) {
    auto item = [](const QString& label, int dir, std::function<void()> fn, bool on = false, bool box = false,
                   bool enabled = true, const QString& tip = {}, const QIcon& icon = {}) {
        MarkItem m;
        m.label = label;
        m.dir = dir;
        m.fn = std::move(fn);
        m.checked = on;
        m.checkable = box;
        m.enabled = enabled;
        m.tip = tip;
        m.icon = icon;
        return m;
    };
    auto opt = [&](const QString& label, int dir, std::function<void()> fn, bool enabled = true, const QString& tip = {}, const QIcon& icon = {}, bool option_available = false, std::function<void()> option_fn = {}) {
        MarkItem m = item(label, dir, fn, false, false, enabled, tip, icon);
        m.optionBox = true;
        if (option_fn) {
            m.optionEnabled = enabled;
            m.option = std::move(option_fn);
        } else {
            m.optionEnabled = enabled && option_available;
            if (m.optionEnabled) m.option = m.fn;
        }
        return m;
    };
    auto mappingCall = [this](const QString& c, QJsonObject call) {
        const QJsonArray t = targets();
        if (!t.isEmpty() && !call.contains("args")) call["args"] = t;
        exec(c, call);
        Host::get()->poke();
    };
    auto mappingOptions = [this, mappingCall](const QString& kind) {
        return std::function<void()>([this, kind, mappingCall] {
            open_uv_mapping_options(this, kind, QPoint(), mappingCall);
        });
    };
    auto sub = [](const QString& label, int dir, const QList<MarkItem>& items, const QString& tip = {}, const QIcon& icon = {}) {
        MarkItem m;
        m.label = label;
        m.dir = dir;
        m.sub = items;
        m.tip = tip;
        m.icon = icon;
        return m;
    };
    auto rule = [](MarkItem m) { m.separator = true; return m; };
    auto unavailable = [&](const QString& label, int dir = -1) {
        return item(label, dir, {}, false, false, false, QStringLiteral("Not implemented yet"));
    };
    auto do_cmd = [this](const QString& c, const QJsonObject& call = QJsonObject()) {
        QJsonObject args = call;
        const QJsonArray t = targets();
        if (!t.isEmpty() && !args.contains("args")) args["args"] = t;
        if (c == "polyFlipUV" || (c == "polyEditUV" && args.contains("angle"))) {
            const QPointF p = pivot();
            if (p.x() < -1e8) return;
            args["usePivot"] = true;
            args["pivotU"] = p.x();
            args["pivotV"] = p.y();
        }
        exec(c, args);
        Host::get()->poke();
    };
    auto run_cmd = [do_cmd](const QString& c, const QJsonObject& call = QJsonObject()) {
        return std::function<void()>([do_cmd, c, call] { do_cmd(c, call); });
    };
    auto tool_fn = [this](const QString& t) { return [this, t] { set_tool(t); Host::get()->poke(); }; };
    auto pick_type = [this](const QString& type, const QString& mode) {
        return [this, type, mode] {
            QJsonArray meshes;
            for (const QString& m : mesh_paths()) meshes.append(m);
            if (meshes.isEmpty()) return;
            const QJsonArray got = ask("texSelectByType", QJsonObject{{"args", meshes}, {"type", type}}).toArray();
            exec("select", got.isEmpty() ? QJsonObject{{"args", meshes}} : QJsonObject{{"args", got}});
            set_mode(mode);
            Host::get()->poke();
        };
    };
    auto overlap = [this](bool over) {
        return [this, over] {
            QJsonArray meshes;
            for (const QString& m : mesh_paths()) meshes.append(m);
            if (meshes.isEmpty()) return;
            const QJsonArray got = ask("polyUVOverlap", QJsonObject{{"args", meshes}, {over ? "overlappingComponents" : "nonOverlappingComponents", true}}).toArray();
            exec("select", got.isEmpty() ? QJsonObject{{"args", meshes}} : QJsonObject{{"args", got}});
            set_mode("face");
            Host::get()->poke();
        };
    };
    auto convert_to = [this](const QString& kind) {
        return [this, kind] {
            exec("convertSelection", QJsonObject{{"args", QJsonArray{kind}}});
            Host::get()->poke();
        };
    };
    auto rotate_uv = [this](double angle) {
        const QPointF p = pivot();
        if (p.x() < -1e8) return;
        QJsonObject call{{"angle", angle}, {"pivotU", p.x()}, {"pivotV", p.y()}};
        const QJsonArray t = targets();
        if (!t.isEmpty()) call["args"] = t;
        exec("polyEditUV", call);
        Host::get()->poke();
    };
    auto mel_cmd = [](const QString& src) {
        return [src] { mel_action(src); Host::get()->poke(); };
    };
    auto map_border = [run_cmd] {
        const auto rect = run_cmd("polyUVRectangle");
        const auto norm = run_cmd("polyNormalizeUV", QJsonObject{{"normalizeType", 0}, {"preserveAspectRatio", false}});
        return std::function<void()>([rect, norm] { rect(); norm(); });
    };
    auto stitch_together_fn = [this] {
        const int type = ask("optionVar", QJsonObject{{"args", QJsonArray{"uvTkStitchType"}}, {"query", true}}).toInt();
        emit stitchTogetherRequested(type == 1);
    };
    auto snap_together_fn = [this] {
        const int dir = ask("optionVar", QJsonObject{{"args", QJsonArray{"polySnapShellDirection"}}, {"query", true}}).toInt();
        emit snapTogetherRequested(dir == 1);
    };
    const QIcon ic_opt = uv_icon("tk_opt", 16);
    const QIcon ic_unfold = uv_icon("tk_unfold", 16);
    const QIcon ic_layout = uv_icon("tk_layout", 16);
    const QIcon ic_gather = uv_icon("tk_gather", 16);
    const QIcon ic_orient = uv_icon("tk_orient", 16);
    const QIcon ic_rand = uv_icon("tk_randomize", 16);
    const QIcon ic_snapstack = uv_icon("tk_snap_stack", 16);
    const QIcon ic_stack = uv_icon("tk_stack", 16);
    const QIcon ic_stackorient = uv_icon("tk_stack_orient", 16);
    const QIcon ic_stacksim = uv_icon("tk_stack_similar", 16);
    const QIcon ic_unstack = uv_icon("tk_unstack", 16);
    auto mapping_items = [&]() -> QList<MarkItem> {
        const QIcon ic_auto = uv_icon("tk_create_auto", 16);
        const QIcon ic_norm = uv_icon("tk_create_normal", 16);
        const QIcon ic_planar = uv_icon("tk_create_planar", 16);
        auto planar = [this, mappingCall] { uv_run_mapping_name("UVPlanarProjection", targets(), mappingCall); };
        auto normal = [this, mappingCall] { uv_run_mapping_name("UVNormalBasedProjection", targets(), mappingCall); };
        auto automatic = [this, mappingCall] { uv_run_mapping_name("UVAutomaticProjection", targets(), mappingCall); };
        return {opt("Planar Mapping", -1, planar, true, "Create UV texture coordinates for the selected object, using a planar projection shape. Best suited for surfaces that are relatively flat or completely visible from a single camera angle", ic_planar, false, mappingOptions("planar")),
                opt("Normal-Based Mapping", -1, normal, true, "Create UV texture coordinates for the current selection by creating a planar projection based on the average vector of its face normals", ic_norm, false, mappingOptions("normal")),
                opt("Automatic Mapping", -1, automatic, true, "Create UV texture coordinates for the selected object or faces by automatically finding the best UV placement using simultaneous projections from multiple planes", ic_auto, false, mappingOptions("auto"))};
    };
    auto unfold_items = [&]() -> QList<MarkItem> {
        auto options = [this, do_cmd] {
            OptionsDialog::open("u3dUnfold", "Unfold", {}, {}, [self = QPointer<UvCanvas>(this), do_cmd](const QJsonObject& call) {
                if (self) do_cmd("u3dUnfold", call);
            });
        };
        return {opt("Unfold", -1, run_cmd("u3dUnfold"), true, "Unwrap the selected objects or shells for better texture space distribution and to remove overlap", ic_unfold, false, options),
                item("Unfold Along U", -1, run_cmd("unfold", QJsonObject{{"optimizeAxis", 1}})),
                item("Unfold Along V", -1, run_cmd("unfold", QJsonObject{{"optimizeAxis", 2}}))};
    };
    auto layout_items = [&]() -> QList<MarkItem> {
        auto options = [this, do_cmd] {
            OptionsDialog::open("u3dLayout", "Layout", {}, {}, [self = QPointer<UvCanvas>(this), do_cmd](const QJsonObject& call) {
                if (self) do_cmd("u3dLayout", call);
            });
        };
        return {opt("Layout UV", -1, [do_cmd] { do_cmd("u3dLayout", OptionsDialog::saved("u3dLayout")); }, true, "Automatically move, rotate and scale UV shells to maximize the usage of UV texture space", ic_layout, true, options),
                item("Layout Along U", -1, run_cmd("texLayoutAlong", QJsonObject{{"direction", "u"}})),
                item("Layout Along V", -1, run_cmd("texLayoutAlong", QJsonObject{{"direction", "v"}}))};
    };
    auto align_items = [&]() -> QList<MarkItem> {
        return {item("Max V", -1, run_cmd("texAlignShells", QJsonObject{{"alignTo", "top"}}), false, false, true, "Align the selected UVs to the maximum V", uv_icon("tk_align_top", 16)),
                item("Center V", -1, run_cmd("texAlignShells", QJsonObject{{"alignTo", "centerV"}}), false, false, true, "Align the selected UVs to the center V", uv_icon("tk_align_mid_v", 16)),
                item("Min V", -1, run_cmd("texAlignShells", QJsonObject{{"alignTo", "bottom"}}), false, false, true, "Align the selected UVs to the minimum V", uv_icon("tk_align_bottom", 16)),
                item("Linear Align", -1, run_cmd("texLinearAlignUVs"), false, false, true, "Align UVs or shell borders along a common linear path", uv_icon("tk_linear_align", 16)),
                item("Min U", -1, run_cmd("texAlignShells", QJsonObject{{"alignTo", "left"}}), false, false, true, "Align the selected UVs to the minimum U", uv_icon("tk_align_left", 16)),
                item("Center U", -1, run_cmd("texAlignShells", QJsonObject{{"alignTo", "centerU"}}), false, false, true, "Align the selected UVs to the center U", uv_icon("tk_align_mid_u", 16)),
                item("Max U", -1, run_cmd("texAlignShells", QJsonObject{{"alignTo", "right"}}), false, false, true, "Align the selected UVs to the maximum U", uv_icon("tk_align_right", 16))};
    };
    auto rotate_items = [&]() -> QList<MarkItem> {
        return {item("Rotate Clockwise", -1, [rotate_uv] { rotate_uv(-90.0); }, false, false, true, "Rotate the selected UVs 90 degrees clockwise", uv_icon("tk_rotate_cw", 16)),
                item("Rotate Counterclockwise", -1, [rotate_uv] { rotate_uv(90.0); }, false, false, true, "Rotate the selected UVs 90 degrees counterclockwise", uv_icon("tk_rotate_ccw", 16))};
    };
    auto straighten_items = [&]() -> QList<MarkItem> {
        return {opt("Straighten Border", -1, run_cmd("polyStraightenUVBorder"), true, "Untangle the border of a UV texture shell, such as an edge that loops around itself; select two consecutive UVs and a third one to define the border to be straightened", uv_icon("tk_straighten_border", 16)),
                item("Straighten Shell", -1, run_cmd("texStraightenShell"), false, false, true, "Straighten a UV shell", uv_icon("tk_straighten_shell", 16)),
                opt("Straighten UVs", -1, run_cmd("texStraightenUVs", QJsonObject{{"angle", 30.0}}), true, "Straighten UV edge loops along U and/or V", uv_icon("tk_straighten_uv", 16))};
    };
    auto snap_items = [&]() -> QList<MarkItem> {
        return {item("Snap Together", -1, snap_together_fn, false, false, true, "Snap two UV shells together using a selected UV point on each shell", uv_icon("tk_snap_together", 16)),
                item("Match Grid", -1, run_cmd("texMatchGrid", QJsonObject{{"gridU", 16.0}, {"gridV", 16.0}}), false, false, true, "Move selected components to the nearest grid intersection", uv_icon("tk_match_grid", 16)),
                item("Match UVs", -1, run_cmd("texMatchUVs", QJsonObject{{"tolerance", 0.01}}), false, false, true, "Move selected UVs to their nearest neighbors", uv_icon("tk_match_uvs", 16))};
    };
    auto dist_shells_items = [&]() -> QList<MarkItem> {
        return {item("Right", -1, run_cmd("texDistributeShells", QJsonObject{{"direction", "right"}, {"spacing", 0.0}})),
                item("Left", -1, run_cmd("texDistributeShells", QJsonObject{{"direction", "left"}, {"spacing", 0.0}})),
                item("Up", -1, run_cmd("texDistributeShells", QJsonObject{{"direction", "up"}, {"spacing", 0.0}})),
                item("Down", -1, run_cmd("texDistributeShells", QJsonObject{{"direction", "down"}, {"spacing", 0.0}})),
                rule(item("Towards Target", -1, run_cmd("texDistributeShellsToTarget")))};
    };
    auto tools_items = [&]() -> QList<MarkItem> {
        return {opt("Cut Tool", -1, tool_fn("cut"), true, "Interactively split UVs by dragging along edges", uv_icon("tk_cut_tool", 16)),
                opt("Sew Tool", -1, tool_fn("sew"), true, "Interactively weld UVs together by dragging along edges", uv_icon("tk_cut_sew_tool", 16)),
                rule(opt("Optimize Tool", -1, tool_fn("brush:optimize"), true, "Interactively untangle and relax the spacing between UVs", uv_icon("tk_opt_tool", 16))),
                opt("Unfold Tool", -1, tool_fn("brush:unfold"), true, "Interactively unwrap a UV mesh and reduce overlaps", uv_icon("tk_unfold_tool", 16)),
                rule(opt("Grab Tool", -1, tool_fn("brush:grab"), true, "Interactively move UVs under the tool cursor", uv_icon("tk_grab", 16))),
                opt("Lattice Tool", -1, tool_fn("lattice"), true, "Modify the layout of multiple components using a lattice deformer", uv_icon("tk_lattice", 16)),
                opt("Pin Tool", -1, tool_fn("brush:pin"), true, "Interactively lock UVs to prevent further modification", uv_icon("tk_pin_tool", 16)),
                opt("Pinch Tool", -1, tool_fn("brush:pinch"), true, "Interactively pull UVs in towards the center of the tool cursor", uv_icon("tk_pinch", 16)),
                opt("Smear Tool", -1, tool_fn("brush:smear"), true, "Interactively pull UVs tangent to their original surface position", uv_icon("tk_smear", 16)),
                opt("Symmetrize Tool", -1, [this] { emit symmetrizeRequested(); }, true, "Interactively mirror UVs across an axis using topological symmetry", uv_icon("tk_symmetrize", 16))};
    };
    auto pin_opt_box = [this] { emit pinOptionsRequested(); };
    auto pin_tool_box = [this] { emit pinToolSettingsRequested(); };
    auto pinning_items = [&]() -> QList<MarkItem> {
        bool hasSel = false, anySelPin = false, allSelPin = false, anyPin = false;
        pin_stats(hasSel, anySelPin, allSelPin, anyPin);
        auto pin_item = [&](const QString& label, std::function<void()> fn, bool enabled, bool checked,
                            const QString& tip, const QIcon& icon, std::function<void()> option = {},
                            bool checkable = false) {
            MarkItem m = item(label, -1, std::move(fn), checked, checkable, enabled, tip, icon);
            if (option) {
                m.optionBox = true;
                m.optionEnabled = enabled;
                m.option = std::move(option);
            }
            return m;
        };
        auto pin_tool = pin_item("Pin Tool", tool_fn("brush:pin"), true, tool() == "brush:pin",
                                 "Interactively lock UVs to prevent further modification", uv_icon("tk_pin_tool", 16),
                                 pin_tool_box, true);
        auto unpin_all = pin_item("Unpin All", [this] {
            QJsonArray meshes;
            for (const QString& m : mesh_paths()) meshes.append(m);
            if (!meshes.isEmpty()) exec("polyPinUV", QJsonObject{{"args", meshes}, {"operation", 2}});
            Host::get()->poke();
        }, anyPin, !anyPin && !mesh_paths().isEmpty(), "Unpin all UVs of the selected objects", uv_icon("tk_unpin_all", 16), {}, true);
        return {
            pin_item("Pin Selection", run_cmd("polyPinUV", QJsonObject{{"value", 1.0}}), hasSel && !allSelPin, hasSel && allSelPin,
                     "Lock the selected UVs so they do not move", uv_icon("tk_pin", 16), pin_opt_box, true),
            pin_tool,
            pin_item("Invert Pinning", run_cmd("polyPinUV", QJsonObject{{"value", 1.0}, {"unpinned", true}}), hasSel,
                     hasSel && anySelPin && !allSelPin, "Invert the pinning of the selected UVs", uv_icon("tk_pin_invert", 16), {}, true),
            pin_item("Unpin Selection", run_cmd("polyPinUV", QJsonObject{{"value", 0.0}}), hasSel && anySelPin,
                     hasSel && !anySelPin, "Unpin the selected UVs", uv_icon("tk_unpin", 16), {}, true),
            unpin_all,
        };
    };

    auto apply_widths = [](QList<MarkItem>& list, const QHash<QString, int>& widths) {
        for (MarkItem& m : list)
            if (widths.contains(m.label)) m.width = widths.value(m.label);
    };

    if ((mods & Qt::ControlModifier) && (mods & Qt::ShiftModifier)) {
        auto sym = [](const char* flag) { return ask("symmetricModelling", QJsonObject{{"query", true}, {"queried", QJsonArray{flag}}}); };
        int at = 0;
        if (sym("symmetry").toBool()) {
            const QString about = sym("about").toString(), axis = sym("axis").toString();
            const int k = axis == "z" ? 2 : axis == "y" ? 1 : 0;
            at = about == "topo" ? 7 : about == "world" ? 4 + k : 1 + k;
        }
        QList<MarkItem> symmetry;
        const char* names[] = {"Off", "Object X", "Object Y", "Object Z", "World X", "World Y", "World Z", "Topology"};
        for (int i = 0; i < 8; ++i)
            symmetry.append(item(names[i], -1, [i] {
                static const char* axis[] = {"", "x", "y", "z", "x", "y", "z"};
                if (i == 7) exec("symmetricModelling", QJsonObject{{"edit", true}, {"topoSymmetry", true}});
                else if (i == 0) exec("symmetricModelling", QJsonObject{{"edit", true}, {"symmetry", false}});
                else exec("symmetricModelling", QJsonObject{{"edit", true}, {"symmetry", true}, {"about", i >= 4 ? "world" : "object"}, {"axis", axis[i]}});
                Host::get()->poke();
            }, at == i, true));
        const bool drag = ask("selectPref", QJsonObject{{"query", true}, {"clickDrag", true}}).toBool();
        auto click_drag = [](bool on) {
            return [on] {
                QSettings().setValue("prefs/clickDrag", on);
                exec_quiet("selectPref", QJsonObject{{"clickDrag", on}});
            };
        };
        const bool backs = ask("selectPref", QJsonObject{{"query", true}, {"preSelectBackfacing", true}}).toBool();
        const bool soft = ask("softSelect", QJsonObject{{"query", true}, {"queried", QJsonArray{"softSelectEnabled"}}}).toInt() != 0;
        QList<MarkItem> soft_items{item("Soft Select", -1, [soft] { exec("softSelect", QJsonObject{{"softSelectEnabled", soft ? 0 : 1}}); Host::get()->poke(); }, soft, true)};
        for (auto [label, mode] : {std::pair{"Volume", 0}, {"Surface", 1}, {"Global", 2}, {"Object", 3}})
            soft_items.append(item(label, -1, [mode = mode] { exec("softSelect", QJsonObject{{"softSelectEnabled", 1}, {"softSelectFalloff", mode}}); Host::get()->poke(); }));
        const QString xc = ask("xformConstraint", QJsonObject{{"query", true}}).toString("none");
        QList<MarkItem> xf;
        for (auto [label, type] : {std::pair{"Off", "none"}, {"Edge", "edge"}, {"Surface", "surface"}}) {
            const QString t = type;
            xf.append(item(label, -1, [t] { exec_quiet("xformConstraint", QJsonObject{{"type", t}}); Host::get()->poke(); }, xc == t, true));
        }
        QList<MarkItem> sel{item("Off", -1, [] { exec("polySelectConstraint", QJsonObject{{"disable", true}}); }),
                            item("Use Constraints...", -1, [] { mel("PolygonSelectionConstraints;"); })};
        MarkItem opts = item("Select Options", -1, [] { mel("PreferencesWindow;"); });
        opts.separator = true;
        MarkingMenu::show_at(global, {sub("Symmetry", 0, symmetry),
                                      item("Pick/Marquee", 6, click_drag(false), !drag, true),
                                      item("Drag/Marquee", 2, click_drag(true), drag, true),
                                      item("Highlight Backfaces", 3, [backs] { exec_quiet("selectPref", QJsonObject{{"preSelectBackfacing", !backs}}); }, backs, true),
                                      sub("Soft Select", 4, soft_items),
                                      sub("Selection Constraints", -1, sel),
                                      sub("Transform Constraints", -1, xf),
                                      opts});
        return;
    }

    // Shift+right: the selection mode's marking menu, with its radial items and the list below.
    if ((mods & Qt::ShiftModifier) && !(mods & Qt::ControlModifier)) {
        QList<MarkItem> items;
        if (mode_ == "edge") {
            items = {
                opt("Move and Sew Edges", 0, run_cmd("polyMapSewMove"), true, "Merge and move UV shells together", uv_icon("tk_cut_sew", 16)),
                item("Straighten Shell", 1, run_cmd("texStraightenShell"), false, false, true, "Straighten a UV shell", uv_icon("tk_straighten_shell", 16)),
                opt("Optimize", 2, run_cmd("u3dOptimize"), true, "Automatically move UVs for better texture space distribution", ic_opt),
                item("Sew", 3, run_cmd("polyMapSew"), false, false, true, "Sew UVs along the selected edges", uv_icon("tk_cut_sew", 16)),
                opt("Stitch Together", 4, stitch_together_fn, true, "Stitch neighboring UV shells together", uv_icon("tk_cut_stitch", 16)),
                item("Cut", 5, run_cmd("polyMapCut"), false, false, true, "Cut UVs along the selected edges", uv_icon("tk_cut_cut", 16)),
                sub("Unfold", 6, unfold_items()),
                item("Orient Shell to Edges", 7, run_cmd("texOrientEdge"), false, false, true, "Orient the selected UV shells using the selected edges", uv_icon("tk_orient_edge", 16))};
            items += sub("Tools", -1, tools_items());
            items += rule(sub("Pinning", -1, pinning_items()));
            apply_widths(items, {{"Move and Sew Edges", 162}, {"Straighten Shell", 128}, {"Optimize", 98}, {"Sew", 72},
                                 {"Stitch Together", 128}, {"Cut", 68}, {"Unfold", 82}, {"Orient Shell to Edges", 154}});
            MarkingMenu::show_at(global, items, window());
            return;
        }
        if (mode_ == "uv") {
            const QIcon ic_dist = uv_icon("tk_distribute", 16);
            const QIcon ic_norm = uv_icon("tk_normalize", 16);
            items = {
                sub("Snap", 0, snap_items()),
                sub("Straighten", 1, straighten_items()),
                opt("Optimize", 2, run_cmd("u3dOptimize"), true, "Automatically move UVs for better texture space distribution", ic_opt),
                sub("Align UVs", 3, align_items()),
                sub("Rotate UVs", 4, rotate_items()),
                sub("Layout", 5, layout_items()),
                sub("Unfold", 6, unfold_items()),
                opt("Normalize", 7, run_cmd("polyNormalizeUV", QJsonObject{{"normalizeType", 1}}), true, "Scale selected components to fit within 0-1 texture space", ic_norm)};
            items += opt("Distribute", -1, run_cmd("texDistributeUVs", QJsonObject{{"direction", "u"}}), true, "Distribute the selected UVs evenly along U", ic_dist);
            items += opt("Flip", -1, run_cmd("polyFlipUV", QJsonObject{{"flipType", 0}}), true, "Flip the selected UVs", uv_icon("tk_flip", 16));
            items += opt("Map Border", -1, map_border(), true, "Map the selected border to the 0 to 1 UV space", uv_icon("tk_rectangle", 16));
            items += opt("Symmetrize", -1, [this] { emit symmetrizeRequested(); }, true, "Mirror the selected UVs across an axis", uv_icon("tk_symmetrize", 16));
            items += opt("Unitize", -1, run_cmd("polyForceUV", QJsonObject{{"unitize", true}}), true, "Place the UVs of the selected faces on the boundary of the 0 to 1 texture space", ic_norm);
            items += rule(opt("Auto Seams", -1, run_cmd("u3dAutoSeam", QJsonObject{{"splitShells", 0.5}}), true, "Automatically select and cut seams for the selected objects or shells", uv_icon("tk_cut_autoseam", 16), false, mappingOptions("autoseam")));
            items += rule(item("Create UV Shell", -1, run_cmd("texCreateShell"), false, false, true, "Create a UV shell along the selected border", uv_icon("tk_cut_create", 16)));
            items += rule(item("Cut UVs", -1, run_cmd("polyMapCut"), false, false, true, "Cut UVs along the selected edges", uv_icon("tk_cut_cut", 16)));
            items += item("Delete UVs", -1, run_cmd("polyMapDel"), false, false, true, "Delete the selected UVs", uv_icon("tk_delete", 16));
            items += opt("Merge UVs", -1, run_cmd("polyMergeUV", QJsonObject{{"distance", 0.01}}), true, "Merge UVs within a distance", uv_icon("tk_cut_stitch", 16));
            items += item("Sew UVs", -1, run_cmd("polyMapSew"), false, false, true, "Sew UVs along the selected edges", uv_icon("tk_cut_sew", 16));
            items += rule(item("Measure Pixel Distance", -1, [this] { uv_measure_pixel_distance(this); }, false, false, true, "Measure the pixel distance between two selected UVs", uv_icon("tk_measure", 16)));
            items += rule(sub("Tools", -1, tools_items()));
            items += rule(sub("Pinning", -1, pinning_items()));
            apply_widths(items, {{"Snap", 76}, {"Straighten", 100}, {"Optimize", 98}, {"Align UVs", 98},
                                 {"Rotate UVs", 106}, {"Layout", 84}, {"Unfold", 82}, {"Normalize", 104}});
            MarkingMenu::show_at(global, items, window());
            return;
        }
        if (mode_ == "face") {
            const QIcon ic_norm = uv_icon("tk_normalize", 16);
            items = {
                sub("Mapping", 0, mapping_items()),
                opt("Straighten UVs", 1, run_cmd("texStraightenUVs", QJsonObject{{"angle", 30.0}}), true, "Straighten UV edge loops along U and/or V", uv_icon("tk_straighten_uv", 16)),
                opt("Optimize", 2, run_cmd("u3dOptimize"), true, "Automatically move UVs for better texture space distribution", ic_opt),
                item("Create UV Shell", 3, run_cmd("texCreateShell"), false, false, true, "Create a UV shell along the selected border", uv_icon("tk_cut_create", 16)),
                sub("Rotate Faces", 4, rotate_items()),
                sub("Layout", 5, layout_items()),
                sub("Unfold", 6, unfold_items()),
                opt("Normalize", 7, run_cmd("polyNormalizeUV", QJsonObject{{"normalizeType", 1}}), true, "Scale selected components to fit within 0-1 texture space", ic_norm)};
            items += item("Cycle", -1, run_cmd("polyRotateUVsByVertex"), false, false, true, "Rotate the U and V values of the selected faces", uv_icon("tk_rotate_cw", 16));
            items += opt("Flip", -1, run_cmd("polyFlipUV", QJsonObject{{"flipType", 0}}), true, "Flip the selected UVs", uv_icon("tk_flip", 16));
            items += opt("Match Grid", -1, run_cmd("texMatchGrid", QJsonObject{{"gridU", 16.0}, {"gridV", 16.0}}), true, "Move selected components to the nearest grid intersection in texture space", uv_icon("tk_match_grid", 16));
            items += opt("Match UVs", -1, run_cmd("texMatchUVs", QJsonObject{{"tolerance", 0.01}}), true, "Move selected UVs to their nearest neighbors", uv_icon("tk_match_uvs", 16));
            items += opt("Symmetrize", -1, [this] { emit symmetrizeRequested(); }, true, "Mirror the selected UVs across an axis", uv_icon("tk_symmetrize", 16));
            items += rule(sub("Tools", -1, tools_items()));
            items += rule(sub("Pinning", -1, pinning_items()));
            apply_widths(items, {{"Mapping", 94}, {"Straighten UVs", 128}, {"Optimize", 98}, {"Create UV Shell", 128},
                                 {"Rotate Faces", 116}, {"Layout", 84}, {"Unfold", 82}, {"Normalize", 104}});
            MarkingMenu::show_at(global, items, window());
            return;
        }
        if (mode_ == "vertex") {
            items = {
                opt("Optimize", 1, run_cmd("u3dOptimize"), true, "Automatically move UVs for better texture space distribution", ic_opt),
                item("Create UV Shell", 2, run_cmd("texCreateShell"), false, false, true, "Create a UV shell along the selected border", uv_icon("tk_cut_create", 16)),
                sub("Layout", 5, layout_items()),
                sub("Unfold", 6, unfold_items()),
                opt("Normalize", 7, run_cmd("polyNormalizeUV", QJsonObject{{"normalizeType", 1}}), true, "Scale selected components to fit within 0-1 texture space", uv_icon("tk_normalize", 16))};
            items += sub("Tools", -1, tools_items());
            items += rule(sub("Pinning", -1, pinning_items()));
            apply_widths(items, {{"Normalize", 104}, {"Unfold", 82}, {"Layout", 84}, {"Optimize", 98}, {"Create UV Shell", 128}});
            MarkingMenu::show_at(global, items, window());
            return;
        }
        // Shell, with Object Mode falling back to it.
        items = {
            sub("Mapping", 0, mapping_items()),
            item("Flip Along V", 1, run_cmd("polyFlipUV", QJsonObject{{"flipType", 1}, {"local", true}, {"cutUV", 1}}), false, false, true, "Flip the position of the selected components horizontally or vertically"),
            opt("Optimize", 2, run_cmd("u3dOptimize"), true, "Automatically move UVs for better texture space distribution", ic_opt),
            sub("Align Shells", 3, align_items()),
            sub("Rotate Shell", 4, rotate_items()),
            sub("Layout", 5, layout_items()),
            sub("Unfold", 6, unfold_items()),
            item("Flip Along U", 7, run_cmd("polyFlipUV", QJsonObject{{"flipType", 0}, {"local", true}, {"cutUV", 1}}), false, false, true, "Flip the position of the selected components horizontally or vertically")};
        items += opt("Auto Seams", -1, run_cmd("u3dAutoSeam", QJsonObject{{"splitShells", 0.5}}), true, "Automatically select and cut seams for the selected objects or shells", uv_icon("tk_cut_autoseam", 16), false, mappingOptions("autoseam"));
        items += rule(opt("Match Grid", -1, run_cmd("texMatchGrid", QJsonObject{{"gridU", 16.0}, {"gridV", 16.0}}), true, "Move selected components to the nearest grid intersection in texture space", uv_icon("tk_match_grid", 16)));
        items += opt("Match UVs", -1, run_cmd("texMatchUVs", QJsonObject{{"tolerance", 0.01}}), true, "Move selected UVs to their nearest neighbors", uv_icon("tk_match_uvs", 16));
        items += opt("Normalize", -1, run_cmd("polyNormalizeUV", QJsonObject{{"normalizeType", 1}}), true, "Scale selected components to fit within 0-1 texture space", uv_icon("tk_normalize", 16));
        items += opt("Straighten Border", -1, run_cmd("polyStraightenUVBorder"), true, "Untangle the border of a UV texture shell, such as an edge that loops around itself; select two consecutive UVs and a third one to define the border to be straightened", uv_icon("tk_straighten_border", 16));
        items += opt("Straighten UVs", -1, run_cmd("texStraightenUVs", QJsonObject{{"angle", 30.0}}), true, "Straighten UV edge loops along U and/or V", uv_icon("tk_straighten_uv", 16));
        items += opt("Unitize", -1, run_cmd("polyForceUV", QJsonObject{{"unitize", true}}), true, "Place the UVs of the selected faces on the boundary of the 0 to 1 texture space", uv_icon("tk_normalize", 16));
        items += rule(sub("Distribute Shells", -1, dist_shells_items(), "Distribute the selected UV shells evenly", uv_icon("tk_distribute", 16)));
        items += item("Gather Shells", -1, run_cmd("texGatherShells"), false, false, true, "Return all selected UV shells outside the default UV range (0-1) back to the default range", ic_gather);
        items += item("Orient Shells", -1, run_cmd("texOrientShells"), false, false, true, "Orient selected UV shells to run parallel with the most adjacent U or V axis", ic_orient);
        items += opt("Randomize Shells", -1, run_cmd("texRandomizeShells", QJsonObject{{"translate", 0.1}, {"rotate", 15.0}, {"scale", 10.0}, {"seed", 1}}), true, "Randomize translation, rotation and/or scaling of UV shells", ic_rand);
        items += item("Snap and Stack Shells", -1, run_cmd("texSnapStackShells"), false, false, true, "Snap and stack multiple shells using selected components on each shell", ic_snapstack);
        items += item("Stack Shells", -1, run_cmd("texStackShells"), false, false, true, "Stack selected UV shells on top of each other", ic_stack);
        items += item("Stack and Orient Shells", -1, [run_cmd] { run_cmd("texStackShells")(); run_cmd("texOrientShells")(); }, false, false, true, "Stack and orient selected UV shells on top of each other", ic_stackorient);
        items += opt("Stack Similar Shells", -1, run_cmd("polyUVStackSimilarShells"), true, "Stack only selected UV shells that are identical in topology and shape on top of each other (Shift + LMB: Options)", ic_stacksim);
        items += opt("Unstack Shells", -1, run_cmd("texUnstackShells"), true, "Unstack selected UV shells and pack them together", ic_unstack);
        items += rule(sub("Tools", -1, tools_items()));
        items += rule(sub("Pinning", -1, pinning_items()));
        apply_widths(items, {{"Mapping", 94}, {"Flip Along V", 112}, {"Optimize", 98}, {"Align Shells", 108},
                             {"Rotate Shell", 110}, {"Layout", 84}, {"Unfold", 82}, {"Flip Along U", 110}});
        MarkingMenu::show_at(global, items, window());
        return;
    }

    // Ctrl+right: the UV selection conversion menu.
    if ((mods & Qt::ControlModifier) && !(mods & Qt::ShiftModifier)) {
        QList<MarkItem> to_edges{
            item("To Edges", -1, convert_to("edge")),
            unavailable("To Edge Perimeter"),
            unavailable("To Edge Loop"),
            unavailable("To Edge Ring"),
            unavailable("To Contained Edges")};
        QList<MarkItem> grow_sub{
            item("Grow", -1, [] { exec("growSelection"); Host::get()->poke(); }, false, false, true, "Grow the selection", uv_icon("grow", 16)),
            item("Grow Along Loop", -1, [] { exec("growSelection", QJsonObject{{"alongLoop", true}}); Host::get()->poke(); }, false, false, true, "Grow the selection along edge loops", uv_icon("grow_along_loop", 16))};
        QList<MarkItem> shrink_sub{
            item("Shrink", -1, [] { exec("shrinkSelection"); Host::get()->poke(); }, false, false, true, "Shrink the selection", uv_icon("shrink", 16)),
            item("Shrink Along Loop", -1, [] { exec("shrinkSelection", QJsonObject{{"alongLoop", true}}); Host::get()->poke(); }, false, false, true, "Shrink the selection along edge loops", uv_icon("shrink_along_loop", 16))};
        QList<MarkItem> to_faces{
            item("To Faces", -1, convert_to("face")),
            unavailable("To Connected Faces"),
            unavailable("To Contained Faces"),
            unavailable("To Face Perimeter"),
            unavailable("To Face Path")};
        QList<MarkItem> to_uvs{
            item("To UVs", -1, convert_to("uv")),
            unavailable("To UV Perimeter"),
            unavailable("To UV Edge Loop")};
        QList<MarkItem> to_vertices{item("To Vertices", -1, convert_to("vertex")), unavailable("To Vertex Perimeter")};
        // Selection Constraints radio state, queried from polySelectConstraint.
        auto qflag = [](const char* f) {
            const QJsonValue v = ask("polySelectConstraint", QJsonObject{{"query", true}, {"queried", QJsonArray{f}}});
            return v.isBool() ? v.toBool() : v.toInt() != 0;
        };
        const int ufo = ask("polySelectConstraint", QJsonObject{{"query", true}, {"queried", QJsonArray{"uvFaceOrientation"}}}).toInt();
        const bool bo = qflag("border"), ubs = qflag("uvBorderSelection"), ulp = qflag("uvEdgeLoopPropagation"),
                   urp = qflag("uvEdgeRingPropagation"), uvs = qflag("uv");
        const bool off = !ufo && !bo && !ubs && !ulp && !urp && !uvs;
        auto sel_constraint = [](int idx) {
            QJsonObject call{{"border", false}, {"uv", false}, {"uvEdgeLoopPropagation", false}, {"uvEdgeRingPropagation", false},
                             {"uvBorderSelection", false}, {"uvFaceOrientation", 0}, {"uvConstraint", true}};
            if (idx == 1) call["uvFaceOrientation"] = 2;
            if (idx == 1 || idx == 2) call["mode"] = 1;
            if (idx == 3) call["border"] = true;
            if (idx == 4) call["uvBorderSelection"] = true;
            if (idx == 5) call["uvEdgeLoopPropagation"] = true;
            if (idx == 6) call["uvEdgeRingPropagation"] = true;
            if (idx == 7) call["uv"] = true;
            exec_quiet("polySelectConstraint", call);
            Host::get()->poke();
        };
        QList<MarkItem> sel_cons{
            item("Off", -1, [sel_constraint] { sel_constraint(0); }, off, true),
            item("Back-Facing", -1, [sel_constraint] { sel_constraint(1); }, ufo == 2, true),
            item("Front-Facing", -1, [sel_constraint] { sel_constraint(2); }, ufo == 1, true),
            item("Geometry Borders", -1, [sel_constraint] { sel_constraint(3); }, bo, true),
            item("Texture Borders", -1, [sel_constraint] { sel_constraint(4); }, ubs, true),
            item("UV Edge Loop", -1, [sel_constraint] { sel_constraint(5); }, ulp, true),
            item("UV Edge Ring", -1, [sel_constraint] { sel_constraint(6); }, urp, true),
            item("UV Shell", -1, [sel_constraint] { sel_constraint(7); }, uvs, true)};
        const QString xc = ask("xformConstraint", QJsonObject{{"query", true}}).toString("none");
        QList<MarkItem> xf{
            item("Off", -1, [] { exec_quiet("xformConstraint", QJsonObject{{"type", "none"}}); Host::get()->poke(); }, xc != "edge", true),
            item("Edge", -1, [] { exec_quiet("xformConstraint", QJsonObject{{"type", "edge"}}); Host::get()->poke(); }, xc == "edge", true)};
        QList<MarkItem> items{
            sub("To Edges", 0, to_edges),
            sub("Grow Selection", 1, grow_sub),
            sub("To UVs", 2, to_uvs),
            item("To UV Shell", 3, mel_cmd("polySelectBorderShell 0;")),
            sub("To Faces", 4, to_faces),
            item("To UV Shell Border", 5, mel_cmd("polySelectBorderShell 1;")),
            sub("To Vertices", 6, to_vertices),
            sub("Shrink Selection", 7, shrink_sub),
            item("Select All", -1, [this] { select_all_uvs(false); }, false, false, true, "Select all"),
            item("Clear Selection", -1, [this] { clear_uv_selection(); }, false, false, true, "Clear Selection"),
            item("Inverse Selection", -1, [this] { select_all_uvs(true); }, false, false, true, "Invert selection"),
            rule(sub("Selection Constraints", -1, sel_cons)),
            sub("Transform Constraints", -1, xf),
            rule(item("Select Back-Facing", -1, pick_type("backFacing", "face"), false, false, true, "Select all back-facing (using counterclockwise winding order) components for the current selection", uv_icon("tk_sel_back", 16))),
            item("Select Front-Facing", -1, pick_type("frontFacing", "face"), false, false, true, "Select all front-facing (using clockwise winding order) components for the current selection", uv_icon("tk_sel_front", 16)),
            item("Select Overlapping", -1, overlap(true), false, false, true, "Select all components that share the same UV space", uv_icon("tk_sel_overlap", 16)),
            item("Select Non-Overlapping", -1, overlap(false), false, false, true, "Select all components that do not share the same UV space", uv_icon("tk_sel_nonoverlap", 16)),
            item("Select Texture Borders", -1, pick_type("textureBorders", "uv"), false, false, true, "Select all components on the borders of UV shells", uv_icon("tk_sel_border", 16)),
            item("Select Unmapped Faces", -1, pick_type("unmapped", "face"), false, false, true, "Select all components with no UV mapping", uv_icon("tk_sel_unmapped", 16)),
            rule(item("Shortest Edge Path Tool", -1, [this] { set_tool("path"); }, false, false, true, "Select shortest edge path between two selected vertices or UVs"))};
        items.append(rule(sub("Pinning", -1, pinning_items(), "Pin, unpin and invert UV pinning")));
        const QHash<QString, int> widths{{"To Edges", 96}, {"Grow Selection", 126}, {"To UVs", 86}, {"To UV Shell", 108},
                                         {"To Faces", 96}, {"To UV Shell Border", 144}, {"To Vertices", 106}, {"Shrink Selection", 130}};
        for (MarkItem& m : items)
            if (widths.contains(m.label)) m.width = widths.value(m.label);
        MarkingMenu::show_at(global, items, window());
        return;
    }

    auto mode = [this](const char* m) { return [this, m = QString(m)] { set_mode(m); }; };
    QList<MarkItem> items = {item("Edge", 0, mode("edge")), item("UV Shell", 7, mode("shell")), item("Vertex", 6, mode("vertex")), item("UV", 2, mode("uv")),
             item("Face", 4, mode("face")), item("Object Mode", 1, mode("object"))};
    items.append(rule(sub("Pinning", -1, pinning_items(), "Pin, unpin and invert UV pinning")));
    if (menus)
        for (QAction* a : menus->actions())
            if (QMenu* m = a->menu(); m && a->text().remove('&') != "Help") {
                emit m->aboutToShow();
                items.append(sub(a->text().remove('&'), -1, mark_items(m)));
            }
    MarkingMenu::show_at(global, items, window());
}

// ---------------------------------------------------------------------------------------------------------------------
// Editor

// Every UV Editor there is, and the tool they are on.
static QList<UvEditor*>& uv_editors() {
    static QList<UvEditor*> all;
    return all;
}
static QString g_uv_tool = "move";

void UvEditor::set_tool_everywhere(const QString& t) {
    g_uv_tool = t;
    for (UvEditor* e : uv_editors()) e->show_tool(t);
}

void UvEditor::show_tool(const QString& t) { canvas_->set_tool(t); }

void UvEditor::apply_flags(const QJsonObject& p) {
    if (p.contains("displayCheckered")) {
        canvas_->show_checker = p["displayCheckered"].toBool();
        canvas_->update();
        exec_quiet("uiPref", QJsonObject{{"args", QJsonArray{"uvChecker", canvas_->show_checker}}});
        Host::get()->poke();
        sync_ui();
    }
    if (p.contains("displayUVShaded")) {
        canvas_->shaded = p["displayUVShaded"].toBool();
        sync_ui();
        canvas_->update();
    }
    if (p["frameAll"].toBool()) canvas_->frame(false);
    if (p["frameSelected"].toBool()) canvas_->frame(true);
}

namespace {

QString uv_button_label(QAbstractButton* button) {
    QString label = button->text();
    label.remove('&');
    label = label.trimmed();
    if (label.isEmpty()) {
        QString tip = button->toolTip().section('\n', 0, 0).trimmed();
        const int colon = tip.indexOf(':');
        if (colon > 0) tip = tip.left(colon).trimmed();
        if (tip.size() > 60) tip = tip.left(57) + QStringLiteral("...");
        label = tip;
    }
    if (label.isEmpty()) label = button->objectName();
    if (label.isEmpty()) label = QStringLiteral("UV Editor button");
    return label;
}

} // namespace

UvEditor::~UvEditor() {
    if (qApp) qApp->removeEventFilter(this);
    // QWidget deletes its buttons after the option and press tables are gone.
    for (auto it = button_options_.cbegin(); it != button_options_.cend(); ++it)
        disconnect(it.key(), &QObject::destroyed, this, nullptr);
}

void UvEditor::set_button_option(QAbstractButton* button, std::function<void()> option) {
    if (!button || !option) return;
    button_options_.insert(button, std::move(option));
    connect(button, &QObject::destroyed, this, [this, button] {
        button_options_.remove(button);
        shift_pressed_.remove(button);
    });
}

bool UvEditor::eventFilter(QObject* watched, QEvent* event) {
    const bool press = event->type() == QEvent::MouseButtonPress || event->type() == QEvent::MouseButtonDblClick;
    if (!press && event->type() != QEvent::MouseButtonRelease)
        return QWidget::eventFilter(watched, event);
    auto* button = qobject_cast<QAbstractButton*>(watched);
    if (!button || button->window() != window()) return QWidget::eventFilter(watched, event);
    bool owns = false;
    for (QWidget* widget = button; widget; widget = widget->parentWidget()) {
        if (widget == this) { owns = true; break; }
        if (widget->isWindow()) break;
    }
    if (!owns) return QWidget::eventFilter(watched, event);
    auto* mouse = static_cast<QMouseEvent*>(event);
    if (press) {
        if (mouse->button() == Qt::LeftButton && (mouse->modifiers() & Qt::ShiftModifier) && button->isEnabled()) {
            shift_pressed_.insert(button);
            return true;
        }
        shift_pressed_.remove(button);
        return QWidget::eventFilter(watched, event);
    }
    if (!shift_pressed_.remove(button)) return QWidget::eventFilter(watched, event);
    if (mouse->button() == Qt::LeftButton && button->isEnabled() && button->rect().contains(mouse->position().toPoint())) {
        if (auto option = button_options_.value(button)) option();
        else uv_warn_no_options(uv_button_label(button));
    }
    return true;
}

UvEditor::UvEditor(QWidget* parent) : QWidget(parent) {
    setObjectName("uvEditor");
    qApp->installEventFilter(this);
    setCursor(Qt::ArrowCursor);
    uv_editors().append(this);
    connect(this, &QObject::destroyed, [this] { uv_editors().removeOne(this); });
    // Made after a context chose a tool: on that tool.
    QTimer::singleShot(0, this, [this] {
        if (g_uv_tool != "move") show_tool(g_uv_tool);
    });
    setWindowTitle("UV Editor");
    auto* v = new QVBoxLayout(this);
    v->setContentsMargins(0, 0, 0, 0);
    v->setSpacing(0);
    canvas_ = new UvCanvas(this);
    connect(canvas_, &UvCanvas::picked, canvas_, &UvCanvas::share_uv_selection);
    connect(canvas_, &UvCanvas::softSelectionChanged, this, [this] {
        sync_toolkit_controls();
        Host::get()->poke();
    });
    connect(canvas_, &UvCanvas::symmetrizeRequested, this, [this] { symmetrize(); });
    connect(canvas_, &UvCanvas::snapTogetherRequested, this, [this](bool b_to_a) { snap_together(b_to_a); });
    connect(canvas_, &UvCanvas::stitchTogetherRequested, this, [this](bool b_to_a) { stitch_together(b_to_a); });
    connect(canvas_, &UvCanvas::stepSnapPressRequested, this, [this] { set_step_snap_hold(true); });
    connect(canvas_, &UvCanvas::stepSnapReleaseRequested, this, [this] { set_step_snap_hold(false); });
    connect(canvas_, &UvCanvas::pinOptionsRequested, this, [this] { show_pin_options(); });
    connect(canvas_, &UvCanvas::pinToolSettingsRequested, this, [this] { show_pin_tool_settings(); });
    connect(canvas_, &UvCanvas::toolChanged, this, [this] { sync_toolkit_controls(); });

    QWidget* menu_bar = build_menu_bar();
    canvas_->menus = qobject_cast<QMenuBar*>(menu_bar);
    v->addWidget(menu_bar);

    // The reference's toolbar: the display icons on the left, the image controls on the right.
    auto* tb = new QToolBar(this);
    tb->setObjectName("uvTopToolbar");
    tb->setFixedHeight(40);
    tb->setIconSize(QSize(22, 22));
    auto* row = new QWidget(tb);
    row->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Preferred);
    auto* rowL = new QHBoxLayout(row);
    rowL->setContentsMargins(5, 0, 5, 0);
    rowL->setSpacing(0);

    auto* left = new QWidget(row);
    auto* ll = new QHBoxLayout(left);
    ll->setContentsMargins(0, 0, 0, 0);
    ll->setSpacing(1);
    auto make_divider = [](QWidget* parent) {
        auto* d = new QFrame(parent);
        d->setFixedSize(9, 22);
        auto* dl = new QVBoxLayout(d);
        dl->setContentsMargins(4, 1, 4, 1);
        auto* line = new QFrame(d);
        line->setFixedWidth(1);
        line->setObjectName("uvDividerLine");
        dl->addWidget(line);
        return d;
    };
    auto icon_button = [&](const QString& kind, const QString& tip, const QString& name, bool checkable) {
        auto* b = new QToolButton(left);
        b->setObjectName(name);
        b->setIcon(uv_icon(kind, 22));
        b->setIconSize(QSize(22, 22));
        b->setFixedSize(22, 22);
        b->setCheckable(checkable);
        b->setToolTip(tip);
        b->setAutoRaise(true);
        return b;
    };
    QToolButton* wire = icon_button("wireframe", "Wireframe: Display UV shells in wireframe and with no shading (4)\nShift + LMB: Options", "uvTbWireframe", true);
    QToolButton* shade = icon_button("shaded", "Shaded: Shade UV shells with semi-transparency to identify overlapped and reversed UVs (5)\nRMB: Shade using Multi-Color mode\nShift + LMB: Options", "uvTbShaded", true);
    QToolButton* dist = icon_button("distortion", "UV Distortion: Identify areas of a UV shell that are stretched (colored red) or compressed (colored blue) (7)\nRMB: Evaluate distortion on a per-object basis\nShift + LMB: Options", "uvTbDistortion", true);
    ll->addWidget(wire);
    ll->addWidget(shade);
    ll->addWidget(dist);
    ll->addWidget(make_divider(left));
    QToolButton* texb = icon_button("texture_borders", "Texture Borders: Emphasize texture border edges using color and thickness (9)\nShift + LMB: Options", "uvTbTextureBorders", true);
    QToolButton* shellb = icon_button("shell_borders", "Shell Borders: Toggle the coloring of selected UV shell border edges (8)", "uvTbShellBorders", true);
    ll->addWidget(texb);
    ll->addWidget(shellb);
    ll->addWidget(make_divider(left));
    QToolButton* grid = icon_button("grid", "Grid: Display a grid in the UV Editor view\nShift + LMB: Options", "uvTbGrid", true);
    QToolButton* iso = icon_button("isolate", "Isolate Select: View current selection in an isolated display mode (Ctrl+1)\nRMB: Options", "uvTbIsolate", true);
    iso->setEnabled(false);
    iso->setToolTip("Not implemented yet");
    ll->addWidget(grid);
    ll->addWidget(iso);
    ll->addWidget(make_divider(left));
    QToolButton* snap = icon_button("snapshot", "UV Snapshot: Save an image file of the current UV layout to then use as a background reference layer for texture work in an image editor", "uvTbSnapshot", false);
    ll->addWidget(snap);

    connect(wire, &QToolButton::clicked, this, [this] { canvas_->shaded = false; sync_ui(); canvas_->update(); });
    connect(shade, &QToolButton::clicked, this, [this] { canvas_->shaded = true; sync_ui(); canvas_->update(); });
    connect(dist, &QToolButton::toggled, this, [this](bool on) { canvas_->show_distortion = on; sync_ui(); canvas_->update(); });
    connect(texb, &QToolButton::toggled, this, [this](bool on) { canvas_->show_texture_borders = on; sync_ui(); canvas_->update(); });
    connect(shellb, &QToolButton::toggled, this, [this](bool on) { canvas_->show_shell_borders = on; sync_ui(); canvas_->update(); });
    connect(grid, &QToolButton::toggled, this, [this](bool on) { canvas_->show_grid = on; sync_ui(); canvas_->update(); });
    connect(snap, &QToolButton::clicked, this, [this] {
        QJsonArray m;
        for (const QString& path : canvas_->mesh_paths()) m.append(path);
        if (m.isEmpty()) return;
        const QString f = QFileDialog::getSaveFileName(this, "UV Snapshot", "uv_snapshot.png", "PNG (*.png)");
        if (f.isEmpty()) return;
        exec("select", QJsonObject{{"args", m}});
        exec("uvSnapshot", QJsonObject{{"name", f}, {"xResolution", 2048}, {"yResolution", 2048}});
    });

    rowL->addWidget(left);
    rowL->addStretch(1);

    auto* right = new QWidget(row);
    auto* rl = new QHBoxLayout(right);
    rl->setContentsMargins(0, 0, 0, 0);
    rl->setSpacing(2);
    auto rbutton = [&](const QString& kind, const QString& tip, const QString& name, bool checkable, int sz = 22) {
        auto* b = new QToolButton(right);
        b->setObjectName(name);
        b->setIcon(uv_icon(kind, sz));
        b->setIconSize(QSize(sz, sz));
        b->setFixedSize(sz, sz);
        b->setCheckable(checkable);
        b->setToolTip(tip);
        b->setAutoRaise(true);
        return b;
    };
    QToolButton* disp = rbutton("display_image", "Display Image: Show or hide the texture image (6)", "uvTbDisplayImage", true);
    QToolButton* chk = rbutton("checker", "Checker Map: Apply a checker texture to the UV mesh\nRMB: Multi-Color mode\nCtrl + Up: Increase checker map size\nCtrl + Down: Decrease checker map size", "uvTbChecker", true);
    auto* popup = new QToolButton(right);
    popup->setText(QString::fromUtf8("\u25be"));
    popup->setFixedSize(12, 22);
    popup->setObjectName("uvTbPopup");
    popup->setToolTip("Textures");
    auto* texField = new QLineEdit(right);
    texField->setObjectName("uvTbTextureField");
    texField->setReadOnly(true);
    texField->setFixedHeight(22);
    texField->setMinimumWidth(100);
    texField->setMaximumWidth(170);
    texField->setToolTip("Textures: the material's texture shown behind the UVs");
    channel_button_ = rbutton("channel_rgb", "Channel Display: Toggle between RGB, RGBA and Alpha-only channel display modes", "uvTbChannel", false);
    QToolButton* dimb = rbutton("dim", "Image Dimming: Reduce the brightness of the currently displayed texture image to more easily view and select components in the UV view", "uvTbDim", true);
    dim_slider_ = new QSlider(Qt::Horizontal, right);
    dim_slider_->setRange(0, 100);
    dim_slider_->setValue(100);
    dim_slider_->setFixedWidth(60);
    dim_slider_->setFixedHeight(22);
    dim_slider_->setToolTip("Image dimming control");
    QToolButton* unf = rbutton("unfiltered", "Unfiltered Image: Turn off pixel blurring to show exact pixel boundaries", "uvTbUnfiltered", true);
    QToolButton* ratio = rbutton("image_ratio", "Image Ratio: Show texture space with the same ratio of width to height as the texture image", "uvTbImageRatio", true);
    QToolButton* psnap = rbutton("pixel_snap", "Pixel Snap: Automatically snap UVs to pixel corners or centers", "uvTbPixelSnap", true);
    QToolButton* bake = rbutton("bake", "UV Editor Baking: Bake the texture image and store it in memory\nRMB: Force texture rebake", "uvTbBake", true);
    QToolButton* psd = rbutton("psd_update", "Update PSD Networks: Refresh all PSD textures in the current scene", "uvTbPsd", false);
    rl->addWidget(disp);
    rl->addWidget(chk);
    rl->addWidget(popup);
    rl->addWidget(texField);
    rl->addWidget(channel_button_);
    rl->addWidget(dimb);
    rl->addWidget(dim_slider_);
    rl->addWidget(make_divider(right));
    rl->addWidget(unf);
    rl->addWidget(ratio);
    rl->addWidget(psnap);
    rl->addWidget(bake);
    rl->addWidget(psd);
    rl->addWidget(make_divider(right));

    auto* expIcon = new QToolButton(right);
    expIcon->setIcon(uv_icon("exposure", 22));
    expIcon->setIconSize(QSize(22, 22));
    expIcon->setFixedSize(22, 22);
    expIcon->setToolTip("Adjust the brightness for display.");
    exposure_field_ = new QDoubleSpinBox(right);
    exposure_field_->setObjectName("uvTbExposure");
    exposure_field_->setRange(-20.0, 20.0);
    exposure_field_->setDecimals(2);
    exposure_field_->setSingleStep(0.1);
    exposure_field_->setValue(0.0);
    exposure_field_->setFixedHeight(22);
    exposure_field_->setFixedWidth(62);
    exposure_field_->setButtonSymbols(QAbstractSpinBox::NoButtons);
    exposure_field_->setToolTip("Adjust the brightness for display.");
    auto* gamIcon = new QToolButton(right);
    gamIcon->setIcon(uv_icon("gamma", 22));
    gamIcon->setIconSize(QSize(22, 22));
    gamIcon->setFixedSize(22, 22);
    gamIcon->setToolTip("Adjust the contrast, or brightness of the midtones in the image for display.");
    gamma_field_ = new QDoubleSpinBox(right);
    gamma_field_->setObjectName("uvTbGamma");
    gamma_field_->setRange(0.01, 10.0);
    gamma_field_->setDecimals(2);
    gamma_field_->setSingleStep(0.1);
    gamma_field_->setValue(1.0);
    gamma_field_->setFixedHeight(22);
    gamma_field_->setFixedWidth(62);
    gamma_field_->setButtonSymbols(QAbstractSpinBox::NoButtons);
    gamma_field_->setToolTip("Adjust the contrast, or brightness of the midtones in the image for display.");
    pipeline_button_ = new QToolButton(right);
    pipeline_button_->setObjectName("uvTbPipeline");
    pipeline_button_->setIcon(uv_icon("pipeline_on", 22, true));
    pipeline_button_->setIconSize(QSize(22, 22));
    pipeline_button_->setFixedSize(22, 22);
    pipeline_button_->setCheckable(true);
    pipeline_button_->setChecked(false);
    pipeline_button_->setEnabled(false);
    pipeline_button_->setToolTip("Not implemented yet");
    view_transform_ = new QComboBox(right);
    view_transform_->setObjectName("uvTbViewTransform");
    view_transform_->addItems({"ACES 1.0 SDR-video (sRGB)", "ACES 1.0 SDR-video (Rec.709)", "ACES 1.0 HDR-video (P3-D65)", "Un-tone-mapped (sRGB)", "Raw"});
    view_transform_->setFixedHeight(22);
    view_transform_->setMinimumWidth(160);
    view_transform_->setEnabled(false);
    view_transform_->setToolTip("Not implemented yet");
    rl->addWidget(expIcon);
    rl->addWidget(exposure_field_);
    rl->addWidget(gamIcon);
    rl->addWidget(gamma_field_);
    rl->addWidget(pipeline_button_);
    rl->addWidget(view_transform_, 1);
    rowL->addWidget(right);

    tb->addWidget(row);
    v->addWidget(tb);

    connect(disp, &QToolButton::toggled, this, [this](bool on) { canvas_->show_image = on; sync_ui(); canvas_->update(); });
    connect(chk, &QToolButton::toggled, this, [this](bool on) {
        canvas_->show_checker = on;
        exec_quiet("uiPref", QJsonObject{{"args", QJsonArray{"uvChecker", on}}});
        sync_ui();
        canvas_->update();
        Host::get()->poke();
    });
    connect(channel_button_, &QToolButton::clicked, this, [this] {
        canvas_->image_channels = (canvas_->image_channels + 1) % 3;
        sync_ui();
        canvas_->update();
    });
    connect(dimb, &QToolButton::toggled, this, [this](bool on) { canvas_->dim_image = on; sync_ui(); canvas_->update(); });
    connect(dim_slider_, &QSlider::valueChanged, this, [this](int val) { canvas_->image_opacity = val / 100.0; canvas_->update(); });
    connect(unf, &QToolButton::toggled, this, [this](bool on) { canvas_->image_unfiltered = on; sync_ui(); canvas_->update(); });
    connect(ratio, &QToolButton::toggled, this, [this](bool on) { canvas_->image_ratio = on; sync_ui(); canvas_->update(); });
    connect(psnap, &QToolButton::toggled, this, [this](bool on) { canvas_->pixel_snap = on; sync_ui(); canvas_->update(); });
    connect(bake, &QToolButton::toggled, this, [this](bool on) {
        exec_quiet("uiPref", QJsonObject{{"args", QJsonArray{"uvEditorBaking", on}}});
        sync_ui();
        Host::get()->poke();
    });
    connect(psd, &QToolButton::clicked, this, [] {
        const QJsonValue r = exec("updatePsdNetworks");
        const QJsonArray files = r.toArray();
        log(files.isEmpty() ? QString("// Warning: Update PSD Networks: there are no PSD networks //") : QString("// Result: %1 updated //").arg(files.size()), files.isEmpty() ? 4 : 1);
        Host::get()->poke();
    });
    connect(popup, &QToolButton::clicked, this, [this, popup] {
        if (!menu_bar_) return;
        for (QAction* a : menu_bar_->actions())
            if (a->text().remove('&') == "Textures" && a->menu()) {
                QMenu* m = a->menu();
                emit m->aboutToShow();
                m->popup(popup->mapToGlobal(QPoint(0, popup->height())));
                break;
            }
    });
    connect(exposure_field_, &QDoubleSpinBox::valueChanged, this, [this](double val) { canvas_->image_exposure = val; canvas_->update(); });
    connect(gamma_field_, &QDoubleSpinBox::valueChanged, this, [this](double val) { canvas_->image_gamma = val; canvas_->update(); });

    toolkit_ = build_toolkit();
    // The canvas, and the UV Toolkit beside it (#108).
    auto* split = new QSplitter(Qt::Horizontal, this);
    split->addWidget(canvas_);
    split->addWidget(toolkit_);
    split->setStretchFactor(0, 1);
    split->setStretchFactor(1, 0);
    split->setSizes({900, 289});
    v->addWidget(split, 1);
    connect(Host::get(), &Host::sceneChanged, this, [this] {
        if (isVisible()) refresh();
    });
    resize(1280, 800);
    canvas_->setFocus(Qt::OtherFocusReason);
    sync_ui();
}

void UvEditor::sync_ui() {
    auto sync_button = [this](const char* name, bool checked) {
        if (auto* b = findChild<QToolButton*>(QString::fromLatin1(name))) {
            QSignalBlocker hold(b);
            b->setChecked(checked);
        }
    };
    sync_button("uvTbWireframe", !canvas_->shaded);
    sync_button("uvTbShaded", canvas_->shaded);
    sync_button("uvTbDistortion", canvas_->show_distortion);
    sync_button("uvTbTextureBorders", canvas_->show_texture_borders);
    sync_button("uvTbShellBorders", canvas_->show_shell_borders);
    sync_button("uvTbGrid", canvas_->show_grid);
    sync_button("uvTbDisplayImage", canvas_->show_image);
    sync_button("uvTbChecker", canvas_->show_checker);
    sync_button("uvTbDim", canvas_->dim_image);
    sync_button("uvTbUnfiltered", canvas_->image_unfiltered);
    sync_button("uvTbImageRatio", canvas_->image_ratio);
    sync_button("uvTbPixelSnap", canvas_->pixel_snap);
    sync_button("uvTbBake", ask("uiPref", QJsonObject{{"args", QJsonArray{"uvEditorBaking"}}}).toBool());
    if (channel_button_) {
        const char* kind = canvas_->image_channels == 0 ? "channel_rgb" : canvas_->image_channels == 1 ? "channel_rgba" : "channel_alpha";
        channel_button_->setIcon(uv_icon(kind, 22));
    }
    auto sync_act = [](QAction* a, bool checked) {
        if (!a) return;
        QSignalBlocker hold(a);
        a->setChecked(checked);
    };
    sync_act(wireframe_act_, !canvas_->shaded);
    sync_act(shaded_act_, canvas_->shaded);
    sync_act(distortion_act_, canvas_->show_distortion);
    sync_act(texture_borders_act_, canvas_->show_texture_borders);
    sync_act(grid_act_, canvas_->show_grid);
    sync_act(display_image_act_, canvas_->show_image);
    sync_act(dim_act_, canvas_->dim_image);
    sync_act(unfiltered_act_, canvas_->image_unfiltered);
    sync_act(image_ratio_act_, canvas_->image_ratio);
    sync_act(pixel_snap_act_, canvas_->pixel_snap);
    for (int i = 0; i < channel_actions_.size(); ++i) sync_act(channel_actions_.at(i), i == canvas_->image_channels);
}

void UvEditor::show_pin_options() {
    QDialog d(this);
    d.setWindowTitle("Pin UVs Options");
    d.setObjectName("uvPinOptionsDialog");
    auto* f = new QFormLayout(&d);
    auto* all = new QCheckBox("All selected", &d);
    all->setObjectName("uvPinAllSelected");
    const QJsonValue cur = ask("optionVar", QJsonObject{{"args", QJsonArray{"polyPinUVAllSelected"}}, {"query", true}});
    all->setChecked(cur.isDouble() ? cur.toDouble() != 0.0 : !cur.isBool() || cur.toBool());
    all->setToolTip("Pin all UVs of the selected objects");
    connect(all, &QCheckBox::toggled, &d, [](bool on) {
        exec_quiet("optionVar", QJsonObject{{"intValue", QJsonArray{"polyPinUVAllSelected", on ? 1 : 0}}});
    });
    f->addRow(all);
    auto* box = new QDialogButtonBox(QDialogButtonBox::Close, &d);
    connect(box, &QDialogButtonBox::rejected, &d, &QDialog::reject);
    connect(box, &QDialogButtonBox::accepted, &d, &QDialog::accept);
    f->addRow(box);
    d.exec();
}

void UvEditor::show_pin_tool_settings() {
    QDialog d(this);
    d.setWindowTitle("Pin Tool Settings");
    d.setObjectName("uvPinToolSettingsDialog");
    auto* f = new QFormLayout(&d);
    auto* radius = new QDoubleSpinBox(&d);
    radius->setObjectName("uvPinToolRadius");
    radius->setRange(4.0, 600.0);
    radius->setDecimals(1);
    radius->setValue(canvas_->brush_radius_px());
    radius->setToolTip("Pin Tool brush radius in pixels");
    auto* strength = new QDoubleSpinBox(&d);
    strength->setObjectName("uvPinToolStrength");
    strength->setRange(0.0, 1.0);
    strength->setDecimals(2);
    strength->setSingleStep(0.05);
    strength->setValue(canvas_->brush_strength());
    strength->setToolTip("Pin Tool paint strength (0-1)");
    auto apply = [this, radius, strength] {
        canvas_->set_brush_radius_px(radius->value());
        canvas_->set_brush_strength(strength->value());
        exec_quiet("optionVar", QJsonObject{{"floatValue", QJsonArray{"uvTkPinToolRadius", radius->value()}}});
        exec_quiet("optionVar", QJsonObject{{"floatValue", QJsonArray{"uvTkPinToolStrength", strength->value()}}});
        canvas_->update();
    };
    f->addRow("Radius (pixels):", radius);
    f->addRow("Strength:", strength);
    auto* hint = new QLabel("Hold Ctrl or Alt while stroking to remove pinning.", &d);
    hint->setObjectName("uvHintLabel");
    f->addRow(hint);
    auto* box = new QDialogButtonBox(QDialogButtonBox::Close, &d);
    connect(box, &QDialogButtonBox::rejected, &d, &QDialog::reject);
    connect(box, &QDialogButtonBox::accepted, &d, &QDialog::accept);
    connect(radius, QOverload<double>::of(&QDoubleSpinBox::valueChanged), &d, [apply](double) { apply(); });
    connect(strength, QOverload<double>::of(&QDoubleSpinBox::valueChanged), &d, [apply](double) { apply(); });
    f->addRow(box);
    d.exec();
    canvas_->setFocus();
}

void UvEditor::run(const QString& cmd, const QJsonObject& call, bool on_selection) {
    QJsonObject c = cmd == "u3dLayout" && call.isEmpty() ? OptionsDialog::saved(cmd) : call;
    QJsonArray t = canvas_->targets();
    if (on_selection && !t.isEmpty()) c["args"] = t;
    if (cmd == "polyEditUV" && c.contains("angle")) {
        // Modify > Rotate turns about the active pivot: the edited pivot, or the selection / UV-area preset.
        const QPointF p = canvas_->pivot();
        if (p.x() < -1e8) return;
        c["pivotU"] = p.x();
        c["pivotV"] = p.y();
        exec("polyEditUV", c);
        return;
    }
    if (cmd == "polyFlipUV") {
        // Transform > Flip mirrors about the active pivot too, as its tooltip says.
        const QPointF p = canvas_->pivot();
        if (p.x() < -1e8) return;
        c["usePivot"] = true;
        c["pivotU"] = p.x();
        c["pivotV"] = p.y();
    }
    exec(cmd, c);
}

void UvEditor::refresh() {
    const QJsonObject data = query("uvData").toObject();
    canvas_->set_data(data);
    // The selection type is shared with the views: a view switched to UVs, UV shells, edges or faces brings the
    // editor along.
    const QString scene = data["uvShell"].toBool() ? "shell" : data["mode"].toString();
    if (scene == "object" || scene == "uv" || scene == "shell" || scene == "edge" || scene == "face" || scene == "vertex") {
        if (scene == "object") {
            // No Object Mode button exists in the toolkit's five-mode group: leave none of them lit.
            QActionGroup* group = nullptr;
            for (QAction* a : mode_buttons_) if (a->actionGroup()) { group = a->actionGroup(); break; }
            if (group) group->setExclusive(false);
            for (QAction* a : mode_buttons_) {
                if (!a->isChecked()) continue;
                QSignalBlocker hold(a);
                a->setChecked(false);
            }
            if (group) group->setExclusive(true);
        } else if (QAction* a = mode_buttons_.value(scene)) {
            if (!a->isChecked()) {
                QSignalBlocker hold(a);
                a->setChecked(true);
            }
        }
        if (scene != canvas_->mode()) canvas_->follow_mode(scene);
    }
    const QJsonArray selNow = state()["selection"].toArray();
    QString uv_mesh = selNow.isEmpty() ? QString() : selNow.last().toString().section('.', 0, 0);
    if (auto* count = findChild<QLabel*>("uvTkSelectionCount")) {
        int total = 0;
        QSet<QString> kinds;
        int objects = 0;
        for (const QJsonValue& v : selNow) {
            const QString item = v.toString();
            QString kind;
            const int n = run_count(item, &kind);
            if (n > 0 && !kind.isEmpty()) {
                total += n;
                kinds.insert(kind);
            } else {
                ++objects;
            }
        }
        QString text = " ";
        if (scene == "shell" && !kinds.isEmpty()) {
            const QJsonArray shells = ask("polyEvaluate", QJsonObject{{"activeUVShells", true}}).toArray();
            const int n = shells.isEmpty() ? total : shells.size();
            text = n == 1 ? "1 UV shell selected" : QString("%1 UV shells selected").arg(n);
        } else if (kinds.size() > 1) {
            text = "Multiple components selected";
        } else if (!kinds.isEmpty() && total > 0) {
            const QString kind = *kinds.begin();
            if (kind == "map") text = total == 1 ? "1 UV selected" : QString("%1 UVs selected").arg(total);
            else if (kind == "f") text = total == 1 ? "1 face selected" : QString("%1 faces selected").arg(total);
            else if (kind == "e") text = total == 1 ? "1 edge selected" : QString("%1 edges selected").arg(total);
            else if (kind == "vtx") text = total == 1 ? "1 vertex selected" : QString("%1 vertices selected").arg(total);
            else text = total == 1 ? "1 component selected" : QString("%1 components selected").arg(total);
        } else if (!kinds.isEmpty() && total == 0) {
            text = " ";
        } else if (objects > 0) {
            text = objects == 1 ? "1 object selected" : QString("%1 objects selected").arg(objects);
        }
        count->setText(text);
    }
    QJsonObject t = query("uvTexture").toObject();
    QJsonArray r = t["repeat"].toArray(), o = t["offset"].toArray();
    canvas_->set_image(t["path"].toString(), r.isEmpty() ? QPointF(1, 1) : QPointF(r.at(0).toDouble(), r.at(1).toDouble()), o.isEmpty() ? QPointF(0, 0) : QPointF(o.at(0).toDouble(), o.at(1).toDouble()));
    refresh_uv_sets_list();
    // The toolbar's texture field names the material's surface shader, as the reference's does.
    if (auto* field = findChild<QLineEdit*>("uvTbTextureField")) {
        QString shader;
        QStringList nodes;
        if (!uv_mesh.isEmpty()) nodes << uv_mesh;
        for (const QString& path : canvas_->mesh_paths()) if (!nodes.contains(path)) nodes << path;
        for (const QString& node : QStringList(nodes)) {
            for (const QJsonValue& sh : ask("listRelatives", QJsonObject{{"args", QJsonArray{node}}, {"shapes", true}, {"fullPath", true}}).toArray())
                if (!nodes.contains(sh.toString())) nodes << sh.toString();
        }
        for (const QString& node : nodes) {
            const QJsonArray sgs = ask("listConnections", QJsonObject{{"args", QJsonArray{node}}, {"type", "shadingEngine"}}).toArray();
            for (const QJsonValue& sg : sgs) {
                const QJsonArray mats = ask("listConnections", QJsonObject{{"args", QJsonArray{sg.toString() + ".surfaceShader"}}}).toArray();
                if (!mats.isEmpty()) { shader = mats.first().toString().section('.', 0, 0); break; }
            }
            if (!shader.isEmpty()) break;
        }
        if (shader.isEmpty() && !t["path"].toString().isEmpty()) shader = QFileInfo(t["path"].toString()).completeBaseName();
        field->setText(shader);
    }
    sync_toolkit_controls();
    if (toolbar_act_) {
        if (auto* tb = findChild<QToolBar*>("uvTopToolbar")) {
            QSignalBlocker hold(toolbar_act_);
            toolbar_act_->setChecked(tb->isVisible());
        }
    }
    sync_ui();
    canvas_->update();
}

} // namespace az
