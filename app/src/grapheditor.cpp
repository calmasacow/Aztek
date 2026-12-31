#include "grapheditor.h"
#include "colorchooser.h"
#include "aztek.h"
#include "host.h"
#include "icons.h"
#include "markingmenu.h"
#include "themes.h"

#include <QAction>
#include <QActionGroup>
#include <QApplication>
#include <QClipboard>
#include <QComboBox>
#include <QContextMenuEvent>
#include <QDesktopServices>
#include <QDialog>
#include <QDialogButtonBox>
#include <QEnterEvent>
#include <QFormLayout>
#include <QHelpEvent>
#include <QResizeEvent>
#include <QSignalBlocker>
#include <QToolTip>
#include <QUrl>
#include <QFrame>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QInputDialog>
#include <QKeyEvent>
#include <QLabel>
#include <QLineEdit>
#include <QMenu>
#include <QMenuBar>
#include <QMessageBox>
#include <QMouseEvent>
#include <QPainter>
#include <QPointer>
#include <QPainterPath>
#include <QPolygonF>
#include <QScrollBar>
#include <QSettings>
#include <QSpinBox>
#include <QSplitter>
#include <QToolBar>
#include <QToolButton>
#include <QTreeWidget>
#include <QVBoxLayout>
#include <QWheelEvent>
#include <algorithm>
#include <cmath>
#include <functional>

namespace az {

QIcon graph_icon(const QString& kind, bool dim = false);

// ---------------------------------------------------------------------------------------------------------------------
// Curve names, colours and drawing helpers

static QString base_channel(const QString& channel) {
    QString c = channel;
    int p = c.indexOf(" (");
    if (p >= 0) c = c.left(p);
    return c;
}

static QString channel_label(const QString& channel) {
    QString base = base_channel(channel);
    QString suffix = channel.mid(base.size()).trimmed();
    QString out;
    if (base == "visibility") {
        out = "Visibility";
    } else if (base.size() == 10 && base.startsWith("translate") && (base.endsWith("X") || base.endsWith("Y") || base.endsWith("Z"))) {
        out = QString("Translate ") + base.back();
    } else if (base.size() == 7 && base.startsWith("rotate") && (base.endsWith("X") || base.endsWith("Y") || base.endsWith("Z"))) {
        out = QString("Rotate ") + base.back();
    } else if (base.size() == 6 && base.startsWith("scale") && (base.endsWith("X") || base.endsWith("Y") || base.endsWith("Z"))) {
        out = QString("Scale ") + base.back();
    } else if (base.startsWith("rotate") && base.size() >= 3 && base.contains("Pivot")) {
        out = base;
    } else {
        out = base;
        if (!out.isEmpty()) out[0] = out[0].toUpper();
    }
    if (!suffix.isEmpty()) out += " " + suffix;
    return out;
}

static int channel_order(const QString& channel) {
    QString base = base_channel(channel).toLower();
    auto comp = [&](const QString& stem) {
        if (base == stem + "x") return 0;
        if (base == stem + "y") return 1;
        if (base == stem + "z") return 2;
        return 9;
    };
    if (base == "visibility") return 0;
    if (base.startsWith("translate")) return 100 + comp("translate");
    if (base.startsWith("rotate")) return 200 + comp("rotate");
    if (base.startsWith("scale")) return 300 + comp("scale");
    return 400 + int(channel.size());
}

static QColor channel_color(const QString& ch, int component) {
    if (ch == "visibility") return QColor(154, 165, 171);
    if (component == 0 || ch.endsWith("X")) return QColor(240, 68, 72);
    if (component == 1 || ch.endsWith("Y")) return QColor(82, 219, 88);
    if (component == 2 || ch.endsWith("Z")) return QColor(72, 142, 232);
    return QColor(110, 210, 210);
}

static double dist_to_segment(QPointF p, QPointF a, QPointF b) {
    QPointF ab = b - a, ap = p - a;
    double l2 = QPointF::dotProduct(ab, ab);
    double t = l2 > 1e-12 ? qBound(0.0, QPointF::dotProduct(ap, ab) / l2, 1.0) : 0.0;
    QPointF q = a + ab * t;
    double dx = p.x() - q.x(), dy = p.y() - q.y();
    return std::hypot(dx, dy);
}

static double nice_step(double units_per_px, double min_px) {
    double raw = units_per_px * min_px;
    if (!(raw > 0)) return 1.0;
    double pw = std::pow(10.0, std::floor(std::log10(raw)));
    for (double m : {1.0, 2.0, 5.0, 10.0})
        if (pw * m >= raw) return pw * m;
    return pw * 10;
}

// ---------------------------------------------------------------------------------------------------------------------
// Canvas

CurveCanvas::CurveCanvas(QWidget* parent) : QWidget(parent) {
    setObjectName("graphCanvas");
    setFocusPolicy(Qt::StrongFocus);
    setMouseTracking(true);
    setMinimumSize(200, 120);
}

QColor CurveCanvas::bg_color() const {
    if (classic_theme()) {
        if (theme_ == 1) return QColor(238, 238, 238);
        if (theme_ == 2) return QColor(54, 54, 54);
        if (theme_ == 3) return QColor(58, 58, 58);
        if (theme_ == 4) return QColor(57, 57, 57);
        return QColor(64, 64, 64);
    }
    return palette().color(QPalette::Base);
}

QColor CurveCanvas::ruler_color() const {
    if (classic_theme()) {
        if (theme_ == 1) return QColor(214, 214, 214);
        if (theme_ == 2) return QColor(43, 43, 43);
        if (theme_ == 3) return QColor(47, 47, 47);
        if (theme_ == 4) return QColor(48, 48, 48);
        return QColor(50, 50, 50);
    }
    return theme_color("chrome");
}

QColor CurveCanvas::grid_color() const {
    if (classic_theme()) {
        if (theme_ == 1) return QColor(206, 206, 206);
        if (theme_ == 2) return QColor(67, 67, 67);
        if (theme_ == 3) return QColor(74, 74, 74);
        if (theme_ == 4) return QColor(68, 68, 68);
        return QColor(74, 74, 74);
    }
    QColor c = theme_color("handle");
    c.setAlpha(150);
    return c;
}

QColor CurveCanvas::text_color() const {
    if (classic_theme()) {
        if (theme_ == 1) return QColor(66, 66, 66);
        if (theme_ == 4) return QColor(166, 166, 166);
        return QColor(188, 188, 188);
    }
    return palette().color(QPalette::WindowText);
}

QColor CurveCanvas::curve_color_for(const CurveView& c) const {
    QColor base = c.color;
    if (theme_ == 2) {
        QString ch = base_channel(c.channel);
        if (ch.startsWith("translate")) return QColor(255, 142, 62);
        if (ch.startsWith("rotate")) return QColor(86, 214, 142);
        if (ch.startsWith("scale")) return QColor(108, 166, 255);
    } else if (theme_ == 3) {
        if (c.component == 0 || c.channel.endsWith("X")) return QColor(86, 180, 233);
        if (c.component == 1 || c.channel.endsWith("Y")) return QColor(230, 159, 0);
        if (c.component == 2 || c.channel.endsWith("Z")) return QColor(204, 121, 167);
        if (base_channel(c.channel) == "visibility") return QColor(240, 228, 66);
    } else if (theme_ == 1) {
        return base.darker(130);
    } else if (!classic_theme() && !active_theme().dark()) {
        return base.darker(125);
    }
    return base;
}

double CurveCanvas::plot_top() const { return ruler_top_ ? 20.0 : 0.0; }
double CurveCanvas::plot_bottom() const { return ruler_top_ ? height() : height() - 20.0; }

QPointF CurveCanvas::to_screen(double t, double v) const {
    return QPointF((t - t0_) / tpp_, plot_top() + (v0_ - v) / vpp_);
}

QPointF CurveCanvas::to_graph(QPointF p) const {
    return QPointF(t0_ + p.x() * tpp_, v0_ - (p.y() - plot_top()) * vpp_);
}

QPointF CurveCanvas::curve_point(int ci, double t, double v) const {
    if (ci >= 0 && ci < maps_.size()) v = v * maps_[ci].first + maps_[ci].second;
    return to_screen(t, v);
}

// Normalized fits each curve between -1 and 1; stacked also gives each its own row.
void CurveCanvas::update_maps() {
    maps_.clear();
    int row = 0;
    for (const CurveView& c : curves_) {
        if (display_ == CurveDisplay::Absolute || !c.visible) {
            maps_.append({1.0, 0.0});
            continue;
        }
        double lo = 1e18, hi = -1e18;
        for (const QPointF& p : c.samples) lo = qMin(lo, p.y()), hi = qMax(hi, p.y());
        for (const auto& k : c.keys) lo = qMin(lo, k[1]), hi = qMax(hi, k[1]);
        double span = hi - lo;
        double scale = span > 1e-9 ? 2.0 / span : 1.0;
        double offset = span > 1e-9 ? -(hi + lo) / span : -lo;
        if (display_ == CurveDisplay::Stacked) offset -= 2.4 * row++;
        maps_.append({scale, offset});
    }
}

void CurveCanvas::set_display(CurveDisplay d) {
    if (display_ == d) return;
    display_ = d;
    update_maps();
    frame_impl(false, true);
}

void CurveCanvas::renormalize() {
    update_maps();
    frame_impl(false, true);
}

void CurveCanvas::refresh_maps() {
    update_maps();
    update();
}

bool CurveCanvas::prune_hidden_selection() {
    bool changed = false;
    for (auto it = sel_.begin(); it != sel_.end();) {
        auto [ci, ki] = *it;
        if (ci >= curves_.size() || !curves_[ci].visible) { it = sel_.erase(it); changed = true; }
        else ++it;
    }
    QSet<QString> visibleNames;
    for (const CurveView& c : curves_)
        if (c.visible) visibleNames.insert(c.curve);
    for (auto it = sel_curves_.begin(); it != sel_curves_.end();) {
        if (!visibleNames.contains(*it)) { it = sel_curves_.erase(it); changed = true; }
        else ++it;
    }
    if (changed) update();
    return changed;
}

QList<QPair<QString, double>> CurveCanvas::selected_times() const {
    QList<QPair<QString, double>> out;
    for (auto [ci, ki] : sel_)
        if (ci < curves_.size() && ki < curves_[ci].keys.size()) out.append({curves_[ci].curve, curves_[ci].keys[ki][0]});
    return out;
}

void CurveCanvas::begin_pending_selection(const QVector<QPair<QString, double>>& times) {
    pending_sel_times_ = times;
    pending_sel_active_ = true;
}

void CurveCanvas::end_pending_selection() {
    pending_sel_active_ = false;
    pending_sel_times_.clear();
}

void CurveCanvas::set_curves(const QVector<CurveView>& c, double time) {
    // Keep selected keys by curve and frame (never by index alone): inserts, deletes, reorders and drags can move keys.
    QVector<QPair<QString, double>> keep;
    if (pending_sel_active_) {
        keep = pending_sel_times_;
    } else {
        for (auto [ci, ki] : sel_) {
            if (ci >= curves_.size() || ki >= curves_[ci].keys.size()) continue;
            keep.append({curves_[ci].curve, curves_[ci].keys[ki][0]});
        }
    }
    curves_ = c;
    sel_.clear();
    QSet<QString> live;
    for (const CurveView& cv : curves_) live.insert(cv.curve);
    sel_curves_.intersect(live);
    for (const auto& ref : keep) {
        int bestC = -1, bestK = -1;
        double bd = 1e300;
        for (int j = 0; j < curves_.size(); ++j) {
            if (curves_[j].curve != ref.first) continue;
            for (int ki = 0; ki < curves_[j].keys.size(); ++ki) {
                double d = std::abs(curves_[j].keys[ki][0] - ref.second);
                if (d < bd) { bd = d; bestC = j; bestK = ki; }
            }
        }
        if (bestC >= 0 && bd <= 1e-4) sel_.insert({bestC, bestK});
    }
    time_ = time;
    update_maps();
    if (!framed_ && !curves_.isEmpty()) {
        framed_ = true;
        view_touched_ = false;
        frame_impl(false, false);
        framed_width_ = width();
    }
    update();
}

void CurveCanvas::push_view(const ViewState& old) {
    if (view_undo_.isEmpty() || view_undo_.last().t0 != old.t0 || view_undo_.last().v0 != old.v0 ||
        view_undo_.last().tpp != old.tpp || view_undo_.last().vpp != old.vpp) {
        view_undo_.append(old);
        while (view_undo_.size() > 64) view_undo_.removeFirst();
    }
    view_redo_.clear();
}

bool CurveCanvas::undo_view(bool redo) {
    QVector<ViewState>& from = redo ? view_redo_ : view_undo_;
    QVector<ViewState>& to = redo ? view_undo_ : view_redo_;
    if (from.isEmpty()) return false;
    ViewState s = from.takeLast();
    to.append(view_state());
    if (to.size() > 64) to.removeFirst();
    return apply_view_state(s);
}

void CurveCanvas::frame(bool selected_only) { frame_impl(selected_only, true); }

void CurveCanvas::frame_impl(bool selected_only, bool record) {
    double t_lo = 1e18, t_hi = -1e18, v_lo = 1e18, v_hi = -1e18;
    for (int ci = 0; ci < curves_.size(); ++ci) {
        if (!curves_[ci].visible) continue;
        for (int ki = 0; ki < curves_[ci].keys.size(); ++ki) {
            if (selected_only && !sel_.contains({ci, ki})) continue;
            auto& k = curves_[ci].keys[ki];
            double shown = ci < maps_.size() ? k[1] * maps_[ci].first + maps_[ci].second : k[1];
            t_lo = qMin(t_lo, k[0]), t_hi = qMax(t_hi, k[0]);
            v_lo = qMin(v_lo, shown), v_hi = qMax(v_hi, shown);
        }
    }
    if (t_lo > t_hi) {
        if (selected_only) frame_impl(false, record);
        return;
    }
    if (t_hi - t_lo < 1) t_lo -= 5, t_hi += 5;
    if (v_hi - v_lo < 1e-3) v_lo -= 1, v_hi += 1;
    double mt = (t_hi - t_lo) * 0.08, mv = (v_hi - v_lo) * 0.12;
    t_lo -= mt, t_hi += mt, v_lo -= mv, v_hi += mv;
    if (record) push_view(view_state());
    tpp_ = (t_hi - t_lo) / qMax(1, width());
    vpp_ = (v_hi - v_lo) / qMax(1.0, height() - 20.0);
    t0_ = t_lo;
    v0_ = v_hi;
    framed_ = true;
    framed_width_ = width();
    if (record) view_touched_ = true;
    update();
}

void CurveCanvas::frame_time(bool selected_only) {
    double t_lo = 1e18, t_hi = -1e18;
    for (int ci = 0; ci < curves_.size(); ++ci) {
        if (!curves_[ci].visible) continue;
        for (int ki = 0; ki < curves_[ci].keys.size(); ++ki) {
            if (selected_only && !sel_.contains({ci, ki})) continue;
            double t = curves_[ci].keys[ki][0];
            t_lo = qMin(t_lo, t), t_hi = qMax(t_hi, t);
        }
    }
    if (t_lo > t_hi) {
        if (selected_only) frame_time(false);
        return;
    }
    if (t_hi - t_lo < 1) t_lo -= 5, t_hi += 5;
    double mt = (t_hi - t_lo) * 0.08;
    t_lo -= mt, t_hi += mt;
    push_view(view_state());
    tpp_ = (t_hi - t_lo) / qMax(1, width());
    t0_ = t_lo;
    framed_ = true;
    view_touched_ = true;
    update();
}

void CurveCanvas::frame_playback_range(double lo, double hi) {
    if (!(hi > lo)) return;
    double span = hi - lo;
    double margin = qMax(1.0, span * 0.04);
    double v_lo = 1e18, v_hi = -1e18;
    for (int ci = 0; ci < curves_.size(); ++ci) {
        if (!curves_[ci].visible) continue;
        for (const auto& k : curves_[ci].keys) {
            double shown = ci < maps_.size() ? k[1] * maps_[ci].first + maps_[ci].second : k[1];
            v_lo = qMin(v_lo, shown), v_hi = qMax(v_hi, shown);
        }
    }
    push_view(view_state());
    tpp_ = (span + 2 * margin) / qMax(1, width());
    t0_ = lo - margin;
    if (v_lo <= v_hi) {
        if (v_hi - v_lo < 1e-3) v_lo -= 1, v_hi += 1;
        double mv = (v_hi - v_lo) * 0.12;
        v_lo -= mv, v_hi += mv;
        vpp_ = (v_hi - v_lo) / qMax(1.0, height() - 20.0);
        v0_ = v_hi;
    }
    framed_ = true;
    view_touched_ = true;
    update();
}

void CurveCanvas::center_time(double t) {
    push_view(view_state());
    t0_ = t - width() * 0.5 * tpp_;
    view_touched_ = true;
    update();
}

void CurveCanvas::resizeEvent(QResizeEvent* e) {
    QWidget::resizeEvent(e);
    if (framed_ && !view_touched_ && !curves_.isEmpty() && width() > 10 && width() != framed_width_) {
        frame_impl(false, false);
        framed_width_ = width();
    }
}

std::array<double, 3> CurveCanvas::sample_window() const {
    double w = qMax(1, width());
    double lo = t0_ - w * tpp_ * 0.25, hi = t0_ + w * tpp_ * 1.25;
    double step = qMax(tpp_ * 3, (hi - lo) / 4000);
    // Before the first framing the view is a guess: cover a wide span.
    if (!framed_) return {-200, 400, 0.5};
    return {std::floor(lo), std::ceil(hi), step};
}

QList<QPair<QString, int>> CurveCanvas::selected_keys() const {
    QList<QPair<QString, int>> out;
    for (auto [ci, ki] : sel_)
        if (ci < curves_.size()) out.append({curves_[ci].curve, ki});
    return out;
}

bool CurveCanvas::curve_is_locked(const QString& curve) const {
    for (const CurveView& c : curves_)
        if (c.curve == curve) return c.locked;
    return false;
}

QList<QPair<QString, int>> CurveCanvas::editable_selected_keys() const {
    QList<QPair<QString, int>> out;
    for (auto [ci, ki] : sel_)
        if (ci < curves_.size() && !curves_[ci].locked && ki < curves_[ci].keys.size())
            out.append({curves_[ci].curve, ki});
    return out;
}

void CurveCanvas::select_all_keys_of(const QSet<QString>& names) {
    sel_.clear();
    for (int ci = 0; ci < curves_.size(); ++ci)
        if (names.contains(curves_[ci].curve))
            for (int ki = 0; ki < curves_[ci].keys.size(); ++ki) sel_.insert({ci, ki});
    emit selectionChanged();
    update();
}

void CurveCanvas::select_unsnapped() {
    sel_.clear();
    for (int ci = 0; ci < curves_.size(); ++ci) {
        if (!curves_[ci].visible) continue;
        for (int ki = 0; ki < curves_[ci].keys.size(); ++ki) {
            double t = curves_[ci].keys[ki][0];
            if (std::abs(t - std::round(t)) > 1e-6) sel_.insert({ci, ki});
        }
    }
    emit selectionChanged();
    update();
}

void CurveCanvas::clear_key_selection() {
    sel_.clear();
    emit selectionChanged();
    update();
}

void CurveCanvas::clear_selection() {
    bool had = !sel_.isEmpty() || !sel_curves_.isEmpty();
    sel_.clear();
    sel_curves_.clear();
    update();
    if (had) emit selectionChanged();
}

void CurveCanvas::delete_keys_matching(const std::function<bool(const QString&, double)>& pred) {
    QJsonArray keys;
    for (int ci = 0; ci < curves_.size(); ++ci) {
        if (curves_[ci].locked) continue;
        for (int ki = 0; ki < curves_[ci].keys.size(); ++ki) {
            if (pred(curves_[ci].curve, curves_[ci].keys[ki][0])) keys.append(QJsonArray{curves_[ci].curve, ki});
        }
    }
    if (keys.isEmpty()) return;
    exec("editKeys", QJsonObject{{"keys", keys}, {"delete", true}});
    sel_.clear();
    emit keysChanged();
}

void CurveCanvas::set_active_curves(const QSet<QString>& names) {
    active_curves_ = names;
    update();
}

void CurveCanvas::set_show_buffer_curves(bool on) { show_buffer_ = on; update(); }
void CurveCanvas::set_show_play_range_shades(bool on) { show_play_shades_ = on; update(); }
void CurveCanvas::set_lock_play_range_shades(bool on) { lock_play_shades_ = on; update(); }
void CurveCanvas::set_highlight_affected_curves(bool on) { highlight_affected_ = on; update(); }
void CurveCanvas::set_show_infinity(bool on) { show_infinity_ = on; update(); }
void CurveCanvas::set_key_display(int mode) { key_display_ = mode; update(); }
void CurveCanvas::set_tangent_display(int mode) { tangent_display_ = mode; update(); }
void CurveCanvas::set_curve_name_display(int mode) { curve_name_display_ = mode; update(); }
void CurveCanvas::set_simple_key_view(bool on) { simple_key_view_ = on; update(); }

void CurveCanvas::set_ruler_top(bool on) {
    if (ruler_top_ == on) return;
    double oldTop = plot_top();
    ruler_top_ = on;
    double newTop = plot_top();
    v0_ -= (newTop - oldTop) * vpp_;
    update();
}

void CurveCanvas::set_theme(int theme) { theme_ = theme; update(); }
void CurveCanvas::set_selection_mask(bool curve, bool key, bool in_tan, bool out_tan) {
    sel_curve_ = curve; sel_key_ = key; sel_in_tan_ = in_tan; sel_out_tan_ = out_tan;
}
void CurveCanvas::set_pre_select_highlight(bool on) {
    pre_select_ = on;
    if (!on) { hover_key_ = {-1, -1}; hover_curve_ = -1; }
    update();
}
void CurveCanvas::set_prefer_selected_curves(bool on) { prefer_selected_ = on; }
void CurveCanvas::set_snap_time_to_selection(bool on) { snap_time_to_sel_ = on; }
void CurveCanvas::set_time_snap(bool on) { time_snap_ = on; }
void CurveCanvas::set_value_snap(bool on) { value_snap_ = on; }
void CurveCanvas::set_drag_constraint(int mode) { drag_constraint_ = mode; }
void CurveCanvas::set_play_range(double lo, double hi) { play_min_ = lo; play_max_ = hi; update(); }

bool CurveCanvas::curve_active(int ci) const {
    if (ci < 0 || ci >= curves_.size()) return false;
    if (active_curves_.contains(curves_[ci].curve)) return true;
    for (const auto& p : sel_)
        if (p.first == ci) return true;
    return false;
}

void CurveCanvas::paintEvent(QPaintEvent*) {
    QPainter p(this);
    p.setRenderHint(QPainter::Antialiasing, true);
    p.fillRect(rect(), bg_color());
    const QRectF plot(0, plot_top(), width(), qMax(1.0, plot_bottom() - plot_top()));
    const QColor grid = grid_color(), txt = text_color();
    const bool classic = classic_theme();
    const QColor playhead = classic ? QColor(244, 228, 60)
                          : (active_theme().dark() ? QColor(244, 228, 60) : QColor(176, 108, 0));
    const QColor zero_line = classic ? (theme_ == 1 ? QColor(150, 150, 150) : QColor(44, 44, 44))
                            : (active_theme().dark() ? theme_color("handle") : theme_color("dim"));
    const QColor edge_line = classic ? (theme_ == 1 ? QColor(160, 160, 160) : QColor(32, 32, 32))
                             : theme_color("border");
    const QColor tick_line = classic ? (theme_ == 1 ? QColor(160, 160, 160) : QColor(120, 120, 120))
                             : theme_color("handle");
    const QColor selected_key_fill = classic ? QColor(248, 248, 248) : palette().color(QPalette::BrightText);
    const QColor selected_key_pen = classic ? QColor(255, 240, 130) : theme_color("hi");
    const QColor key_pen = classic ? QColor(28, 28, 28) : theme_color("border");
    const QColor hover_ring = classic ? QColor(255, 255, 255) : palette().color(QPalette::BrightText);

    // Play range shades.
    if (show_play_shades_ && play_max_ > play_min_) {
        double x0 = to_screen(play_min_, 0).x(), x1 = to_screen(play_max_, 0).x();
        QColor shade = classic ? (theme_ == 1 ? QColor(0, 0, 0, 18) : QColor(0, 0, 0, 32))
                               : QColor(0, 0, 0, active_theme().dark() ? 32 : 18);
        p.save();
        p.setClipRect(plot);
        p.fillRect(QRectF(0, plot.top(), qBound(0.0, x0, plot.right()), plot.height()), shade);
        p.fillRect(QRectF(qBound(0.0, x1, plot.right()), plot.top(), plot.right() - qBound(0.0, x1, plot.right()), plot.height()), shade);
        p.restore();
    }

    p.save();
    p.setClipRect(plot);

    // Grid with labels: frames along the top or bottom ruler, values down the left.
    double ts = qMax(1.0, nice_step(tpp_, 60)), vs = nice_step(vpp_, 40);
    QFont f = font();
    f.setPointSizeF(qMax(6.5, f.pointSizeF() - 1));
    p.setFont(f);
    QPointF g0 = to_graph(QPointF(0, plot.bottom())), g1 = to_graph(QPointF(width(), plot.top()));
    QVector<double> timeTicks;
    for (double t = std::floor(g0.x() / ts) * ts; t <= g1.x() + ts * 0.5; t += ts) timeTicks.append(t);
    for (double t : timeTicks) {
        double x = to_screen(t, 0).x();
        p.setPen(grid);
        p.drawLine(QPointF(x, plot.top()), QPointF(x, plot.bottom()));
    }
    for (double v = std::floor(g0.y() / vs) * vs; v <= g1.y() + vs * 0.5; v += vs) {
        double y = to_screen(0, v).y();
        QColor gc = grid;
        if (std::abs(v) < vs * 1e-6) gc = zero_line;
        p.setPen(gc);
        p.drawLine(QPointF(0, y), QPointF(width(), y));
        p.setPen(txt);
        p.drawText(QPointF(3, y - 2), QString::number(std::abs(v) < vs * 1e-6 ? 0 : v, 'g', 5));
    }

    // Current frame line.
    double tx = to_screen(time_, 0).x();
    p.setPen(QPen(playhead, 1.5));
    p.drawLine(QPointF(tx, plot.top()), QPointF(tx, plot.bottom()));

    QVector<int> selCount(curves_.size(), 0);
    for (const auto& kp : sel_)
        if (kp.first >= 0 && kp.first < selCount.size()) ++selCount[kp.first];
    QVector<bool> activeCurve(curves_.size(), false);
    for (int ci = 0; ci < curves_.size(); ++ci) activeCurve[ci] = selCount[ci] > 0 || active_curves_.contains(curves_[ci].curve);

    for (int ci = 0; ci < curves_.size(); ++ci) {
        const CurveView& c = curves_[ci];
        if (!c.visible || c.samples.isEmpty()) continue;
        const QColor col = curve_color_for(c);
        // Buffer curve behind, only when Show Buffer Curves is on.
        if (show_buffer_ && !c.buffer.isEmpty()) {
            QPainterPath held;
            bool started = false;
            for (const QPointF& s : c.buffer) {
                QPointF q = curve_point(ci, s.x(), s.y());
                if (!started) { held.moveTo(q); started = true; } else held.lineTo(q);
            }
            p.setPen(QPen(classic ? QColor(125, 125, 125) : theme_color("disabled"), 1));
            p.setBrush(Qt::NoBrush);
            p.drawPath(held);
        }
        bool any_sel = sel_curves_.contains(c.curve) || selCount[ci] > 0;
        bool has_sel_key = selCount[ci] > 0;

        // The curve itself, its infinities clipped when Infinity is off.
        double firstT = c.keys.isEmpty() ? -1e300 : c.keys.first()[0];
        double lastT = c.keys.isEmpty() ? 1e300 : c.keys.last()[0];
        QPainterPath path;
        bool started = false;
        for (const QPointF& s : c.samples) {
            if (!show_infinity_ && !c.keys.isEmpty() && (s.x() < firstT - 1e-6 || s.x() > lastT + 1e-6)) continue;
            QPointF q = curve_point(ci, s.x(), s.y());
            if (!started) { path.moveTo(q); started = true; } else path.lineTo(q);
        }
        p.setPen(QPen(any_sel || hover_curve_ == ci ? col.lighter(128) : col, any_sel ? 1.7 : 1.3));
        p.setBrush(Qt::NoBrush);
        if (started) p.drawPath(path);

        // Highlight the segments around selected keys, merging neighbouring spans and sampling once.
        if (highlight_affected_ && has_sel_key && !c.keys.isEmpty()) {
            QVector<QPair<double, double>> spans;
            for (int ki = 0; ki < c.keys.size(); ++ki) {
                if (!sel_.contains({ci, ki})) continue;
                double loT = ki > 0 ? c.keys[ki - 1][0] : c.keys[ki][0] - 1;
                double hiT = ki + 1 < c.keys.size() ? c.keys[ki + 1][0] : c.keys[ki][0] + 1;
                if (!spans.isEmpty() && loT <= spans.last().second + 1e-6) spans.last().second = qMax(spans.last().second, hiT);
                else spans.append({loT, hiT});
            }
            QPainterPath seg;
            bool segStarted = false;
            int sp = 0;
            for (const QPointF& s : c.samples) {
                while (sp < spans.size() && s.x() > spans[sp].second + 1e-6) ++sp;
                bool inside = sp < spans.size() && s.x() >= spans[sp].first - 1e-6 && s.x() <= spans[sp].second + 1e-6;
                if (!inside) { segStarted = false; continue; }
                QPointF q = curve_point(ci, s.x(), s.y());
                if (!segStarted) { seg.moveTo(q); segStarted = true; } else seg.lineTo(q);
            }
            p.setPen(QPen(col.lighter(150), 2.8));
            p.setBrush(Qt::NoBrush);
            p.drawPath(seg);
        }

        // Curve name.
        bool nameShown = curve_name_display_ == 0 || (curve_name_display_ == 2 && activeCurve[ci]);
        if (nameShown) {
            QString name = channel_label(c.channel);
            QPointF at = c.keys.isEmpty() ? QPointF(8, plot.top() + 16) : curve_point(ci, c.keys.last()[0], c.keys.last()[1]);
            if (!plot.contains(at)) at = QPointF(8, plot.top() + 16);
            p.setPen(col.lighter(120));
            p.drawText(at + QPointF(6, -5), name);
        }

        // Tangent handles.
        for (int ki = 0; ki < c.keys.size(); ++ki) {
            bool keySel = sel_.contains({ci, ki});
            bool showTan = tangent_display_ == 0 || (tangent_display_ == 2 && keySel);
            if (showTan && key_display_ != 1) {
                auto& k = c.keys[ki];
                QPointF at = curve_point(ci, k[0], k[1]);
                for (int side : {-1, 1}) {
                    QPointF h = handle_point(ci, ki, side);
                    bool dragged = mode_ == Mode::Handle && handle_[0] == ci && handle_[1] == ki && handle_[2] == side;
                    p.setPen(QPen(dragged ? QColor(255, 220, 40) : QColor(170, 126, 72), 1));
                    p.drawLine(at, h);
                    p.setBrush(QColor(198, 142, 80));
                    p.drawEllipse(h, 2.5, 2.5);
                }
            }
        }

        // Keys.
        bool drawKeys = key_display_ == 0 || (key_display_ == 2 && activeCurve[ci]);
        if (drawKeys && key_display_ != 1) {
            for (int ki = 0; ki < c.keys.size(); ++ki) {
                auto& k = c.keys[ki];
                QPointF at = curve_point(ci, k[0], k[1]);
                bool s = sel_.contains({ci, ki});
                QColor fill = s ? selected_key_fill : (c.muted ? col.darker(170) : QColor(242, 154, 42));
                if (theme_ == 1 && !s) fill = col.darker(120);
                else if (!classic && !s && !active_theme().dark()) fill = col.darker(115);
                p.setPen(QPen(s ? selected_key_pen : key_pen, 1));
                p.setBrush(fill);
                if (simple_key_view_) {
                    p.drawEllipse(at, 2.5, 2.5);
                } else if (theme_ == 4) {
                    QPolygonF d;
                    d << at + QPointF(0, -4) << at + QPointF(4, 0) << at + QPointF(0, 4) << at + QPointF(-4, 0);
                    p.drawPolygon(d);
                } else {
                    p.drawRect(QRectF(at.x() - 3, at.y() - 3, 6, 6));
                }
                if (pre_select_ && hover_key_ == qMakePair(ci, ki)) {
                    p.setPen(QPen(hover_ring, 1.4));
                    p.setBrush(Qt::NoBrush);
                    p.drawEllipse(at, 5.5, 5.5);
                }
            }
        }
    }
    if (mode_ == Mode::Marquee) {
        QRectF r = QRectF(press_, last_).normalized();
        QColor mc = classic ? (theme_ == 1 ? QColor(40, 40, 40) : QColor(230, 230, 230))
                            : palette().color(QPalette::WindowText);
        p.setPen(QPen(mc, 1, Qt::DashLine));
        p.setBrush(Qt::NoBrush);
        p.drawRect(r);
    }
    if (curves_.isEmpty()) {
        p.setPen(txt);
        p.drawText(plot, Qt::AlignCenter, "Select animated objects to see their curves.");
    }
    p.restore();

    // Time ruler on top or at the bottom, with tick labels and the playhead handle.
    QRectF ruler(0, ruler_top_ ? 0 : height() - 20, width(), 20);
    p.fillRect(ruler, ruler_color());
    p.setPen(QPen(edge_line, 1));
    double edgeY = ruler_top_ ? ruler.bottom() : ruler.top();
    p.drawLine(QPointF(0, edgeY), QPointF(width(), edgeY));
    p.setPen(txt);
    p.setFont(f);
    double labelStep = qMax(1.0, nice_step(tpp_, 52));
    QPointF rg0 = to_graph(QPointF(0, plot.bottom())), rg1 = to_graph(QPointF(width(), plot.top()));
    for (double t = std::floor(rg0.x() / labelStep) * labelStep; t <= rg1.x() + labelStep * 0.5; t += labelStep) {
        double x = to_screen(t, 0).x();
        if (x < -10 || x > width() + 10) continue;
        p.setPen(QPen(tick_line, 1));
        if (ruler_top_) p.drawLine(QPointF(x, ruler.bottom() - 5), QPointF(x, ruler.bottom()));
        else p.drawLine(QPointF(x, ruler.top()), QPointF(x, ruler.top() + 5));
        p.setPen(txt);
        p.drawText(QPointF(x + 3, ruler.bottom() - 6), QString::number(t, 'g', 6));
    }
    // Playhead.
    double hx = to_screen(time_, 0).x();
    const QColor& ph = playhead;
    p.setPen(QPen(ph, 1.4));
    p.drawLine(QPointF(hx, ruler.top()), QPointF(hx, ruler.bottom()));
    QPolygonF tri;
    if (ruler_top_) {
        tri << QPointF(hx - 5, ruler.top()) << QPointF(hx + 5, ruler.top()) << QPointF(hx, ruler.top() + 11);
    } else {
        tri << QPointF(hx - 5, ruler.bottom()) << QPointF(hx + 5, ruler.bottom()) << QPointF(hx, ruler.bottom() - 11);
    }
    p.setPen(Qt::NoPen);
    p.setBrush(ph);
    p.drawPolygon(tri);
    if (ruler_top_) {
        p.setPen(QPen(ph, 2.0));
        p.drawLine(QPointF(hx, 20), QPointF(hx, 20));
    }
}

QPointF CurveCanvas::handle_point(int ci, int ki, int side) const {
    const CurveView& c = curves_[ci];
    const auto& k = c.keys[ki];
    QPointF at = curve_point(ci, k[0], k[1]);
    double scale = ci < maps_.size() ? maps_[ci].first : 1.0;
    double slope = side < 0 ? k[2] : k[3];
    QPointF d(1 / tpp_, -slope * scale / vpp_);
    double len = std::hypot(d.x(), d.y());
    QPointF h = at + d / len * 40 * side;
    if (c.weighted && ki < c.handles.size()) {
        const auto& w = c.handles[ki];
        double hx = side < 0 ? w[0] : w[2], hy = side < 0 ? w[1] : w[3];
        h = at + QPointF(hx / tpp_, -hy * scale / vpp_) * side;
    }
    return h;
}

std::array<int, 3> CurveCanvas::handle_at(QPointF pos) const {
    std::array<int, 3> best{-1, -1, 0};
    // Only pick handles that the paint path draws.
    if (key_display_ == 1 || tangent_display_ == 1) return best;
    double bd = 6;
    for (auto [ci, ki] : sel_) {
        if (ci >= curves_.size() || !curves_[ci].visible || curves_[ci].locked || ki >= curves_[ci].keys.size()) continue;
        for (int side : {-1, 1}) {
            if (side < 0 && !sel_in_tan_) continue;
            if (side > 0 && !sel_out_tan_) continue;
            double d = QLineF(handle_point(ci, ki, side), pos).length();
            if (d < bd) bd = d, best = {ci, ki, side};
        }
    }
    return best;
}

// Dragging a tangent handle: the key's tangent on that side turns to point at the pointer (and, on a weighted curve,
// takes its length), through keyTangent -ix -iy or -ox -oy, so locked tangents turn together and one undo step takes
// the drag back. Shift keeps the handle's direction, so on a weighted curve only its length changes.
void CurveCanvas::apply_handle(QPointF to, bool final) {
    auto [ci, ki, side] = handle_;
    if (ci < 0 || ci >= curves_.size() || ki >= curves_[ci].keys.size()) return;
    const CurveView& c = curves_[ci];
    const auto& k = c.keys[ki];
    QPointF key = curve_point(ci, k[0], k[1]);
    QPointF d = to - key;
    if (axis_lock_ == -1) {
        // Along the direction the handle had.
        double along = QPointF::dotProduct(d, handle_dir_);
        d = handle_dir_ * along;
    }
    // From the key towards the handle, in frames and the curve's own value; the in handle points back in time.
    double scale = ci < maps_.size() && std::abs(maps_[ci].first) > 1e-12 ? maps_[ci].first : 1.0;
    double dt = d.x() * tpp_ * side, dv = -d.y() * vpp_ / scale * side;
    if (dt < 1e-6) dt = 1e-6;
    if (drag_applied_) aztek_retract();
    drag_applied_ = false;
    // The handle is a third of the tangent: three times it, x in seconds.
    double fps = ask("playbackOptions", QJsonObject{{"query", true}, {"queried", QJsonArray{"framesPerSecond"}}}).toDouble(24);
    if (fps <= 0) fps = 24;
    double x = 3.0 * dt / fps, y = 3.0 * dv;
    QJsonObject call{{"args", QJsonArray{c.curve}}, {"edit", true}, {"time", QJsonArray{k[0], k[0]}}};
    call[side < 0 ? "ix" : "ox"] = x;
    call[side < 0 ? "iy" : "oy"] = y;
    QJsonValue r = final ? exec("keyTangent", call) : exec_quiet("keyTangent", call);
    drag_applied_ = !r.isUndefined() && !final;
    emit keysChanged();
}

QPair<int, int> CurveCanvas::key_at(QPointF pos) const {
    if (!sel_key_) return {-1, -1};
    QSet<int> restrict;
    if (prefer_selected_ && !sel_.isEmpty())
        for (const auto& kp : sel_) restrict.insert(kp.first);
    QPair<int, int> best{-1, -1};
    double bd = 7;
    for (int ci = 0; ci < curves_.size(); ++ci) {
        if (!curves_[ci].visible) continue;
        if (!restrict.isEmpty() && !restrict.contains(ci)) continue;
        for (int ki = 0; ki < curves_[ci].keys.size(); ++ki) {
            auto& k = curves_[ci].keys[ki];
            double d = QLineF(curve_point(ci, k[0], k[1]), pos).length();
            if (d < bd) bd = d, best = {ci, ki};
        }
    }
    return best;
}

int CurveCanvas::curve_at(QPointF pos) const {
    int best = -1;
    double bd = 6.0;
    QSet<int> restrict;
    if (prefer_selected_ && !sel_.isEmpty())
        for (const auto& kp : sel_) restrict.insert(kp.first);
    for (int ci = 0; ci < curves_.size(); ++ci) {
        const CurveView& c = curves_[ci];
        if (!c.visible || c.samples.size() < 2) continue;
        if (!restrict.isEmpty() && !restrict.contains(ci)) continue;
        const double firstT = c.keys.isEmpty() ? -1e300 : c.keys.first()[0];
        const double lastT = c.keys.isEmpty() ? 1e300 : c.keys.last()[0];
        bool started = false;
        QPointF prev;
        for (const QPointF& sample : c.samples) {
            if (!show_infinity_ && !c.keys.isEmpty() && (sample.x() < firstT - 1e-6 || sample.x() > lastT + 1e-6)) {
                started = false;
                continue;
            }
            QPointF now = curve_point(ci, sample.x(), sample.y());
            if (started) {
                double d = dist_to_segment(pos, prev, now);
                if (d < bd) bd = d, best = ci;
            }
            prev = now;
            started = true;
        }
    }
    return best;
}

// What an animation curve drives, as setKeyframe takes it.
static QJsonArray plugs_of_curve(const QString& curve) {
    return ask("listConnections", QJsonObject{{"args", QJsonArray{curve}}, {"plugs", true}, {"destination", true}, {"source", false}}).toArray();
}

static QString curve_driven_node(const QString& curve, const QVector<CurveView>& curves) {
    for (const CurveView& cv : curves)
        if (cv.curve == curve && !cv.node.isEmpty()) return cv.node;
    for (const QJsonValue& v : plugs_of_curve(curve)) {
        const QString plug = v.toString();
        const int dot = plug.lastIndexOf('.');
        if (dot > 0) return plug.left(dot);
    }
    return {};
}

static QString g_curve_tool = "select";

void CurveCanvas::set_tool(const QString& t) { g_curve_tool = t; }
QString CurveCanvas::tool() { return g_curve_tool; }

void CurveCanvas::mousePressEvent(QMouseEvent* e) {
    if (marking_held_ && e->modifiers() == Qt::ShiftModifier && e->button() == Qt::LeftButton) {
        emit markingMenuRequested(e->globalPosition().toPoint());
        return;
    }
    press_ = last_ = e->position();
    bool alt = e->modifiers() & Qt::AltModifier;
    bool inRuler = ruler_top_ ? press_.y() < 20 : press_.y() > height() - 20;
    auto beginMove = [this] {
        drag_key_indices_ = selected_keys();
        drag_sel_times_.clear();
        drag_anchor_valid_ = false;
        QString anchorCurve;
        for (auto [ci, ki] : sel_) {
            if (ci >= curves_.size() || curves_[ci].locked || ki >= curves_[ci].keys.size()) continue;
            const auto& key = curves_[ci].keys[ki];
            drag_sel_times_.append({curves_[ci].curve, key[0]});
            if (!drag_anchor_valid_ || key[0] < drag_anchor_t_ ||
                (key[0] == drag_anchor_t_ && curves_[ci].curve < anchorCurve)) {
                drag_anchor_t_ = key[0];
                drag_anchor_v_ = key[1];
                anchorCurve = curves_[ci].curve;
                drag_anchor_valid_ = true;
            }
        }
    };
    if (alt && e->button() == Qt::MiddleButton) mode_ = Mode::Pan;
    else if (alt && e->button() == Qt::RightButton) mode_ = Mode::Zoom;
    else if (e->button() == Qt::LeftButton && g_curve_tool == "dolly") mode_ = Mode::Zoom;
    else if (e->button() == Qt::LeftButton && g_curve_tool == "track") mode_ = Mode::Pan;
    else if (e->button() == Qt::LeftButton && g_curve_tool == "time") {
        mode_ = Mode::Scrub;
        emit timeDragged(std::round(to_graph(e->position()).x()));
        return;
    } else if (e->button() == Qt::LeftButton && inRuler) {
        // The ruler always scrubs, whatever key tool is active.
        mode_ = Mode::Scrub;
        emit timeDragged(std::round(to_graph(e->position()).x()));
        return;
    } else if ((e->button() == Qt::LeftButton || e->button() == Qt::MiddleButton) && handle_at(e->position())[0] >= 0) {
        handle_ = handle_at(e->position());
        QPointF key = curve_point(handle_[0], curves_[handle_[0]].keys[handle_[1]][0], curves_[handle_[0]].keys[handle_[1]][1]);
        QPointF dir = handle_point(handle_[0], handle_[1], handle_[2]) - key;
        double len = std::hypot(dir.x(), dir.y());
        handle_dir_ = len > 1e-9 ? dir / len : QPointF(handle_[2], 0);
        mode_ = Mode::Handle;
        drag_applied_ = false;
        axis_lock_ = (e->modifiers() & Qt::ShiftModifier) ? -1 : 0;
        update();
        return;
    } else if (e->button() == Qt::LeftButton && (g_curve_tool == "move" || g_curve_tool == "region") && !sel_.isEmpty() && key_at(e->position()).first < 0) {
        mode_ = Mode::Move;
        drag_applied_ = false;
        axis_lock_ = (e->modifiers() & Qt::ShiftModifier) ? -1 : 0;
        beginMove();
    } else if (e->button() == Qt::LeftButton && (g_curve_tool == "set" || g_curve_tool == "insert") && !curves_.isEmpty()) {
        // A key on the nearest curve at this frame: insert keeps the curve's shape, set puts the key where the click is.
        QPointF g = to_graph(e->position());
        int best = -1;
        double bd = 1e300;
        for (int i = 0; i < curves_.size(); ++i) {
            if (!curves_[i].visible) continue;
            const auto& keys = curves_[i].keys;
            const double firstT = keys.isEmpty() ? -1e300 : keys.first()[0];
            const double lastT = keys.isEmpty() ? 1e300 : keys.last()[0];
            for (const QPointF& s : curves_[i].samples) {
                if (!show_infinity_ && !keys.isEmpty() && (s.x() < firstT - 1e-6 || s.x() > lastT + 1e-6)) continue;
                double d = QLineF(curve_point(i, s.x(), s.y()), e->position()).length();
                if (d < bd) bd = d, best = i;
            }
        }
        if (best >= 0) {
            const double t = std::round(g.x());
            QJsonArray plugs = plugs_of_curve(curves_[best].curve);
            if (plugs.isEmpty() && curves_[best].clipCurve) plugs.append(curves_[best].curve);
            QJsonObject call{{"args", plugs}, {"time", t}};
            if (g_curve_tool == "insert") call["insert"] = true;
            else call["value"] = g.y();
            exec("setKeyframe", call);
            emit keysChanged();
        }
        return;
    } else if (e->button() == Qt::LeftButton) {
        auto hit = key_at(e->position());
        bool shift = e->modifiers() & Qt::ShiftModifier, ctrl = e->modifiers() & Qt::ControlModifier;
        if (hit.first >= 0 && sel_key_) {
            if (shift && !ctrl) {
                if (sel_.contains(hit)) sel_.remove(hit);
                else sel_.insert(hit);
            } else if (ctrl) {
                sel_.remove(hit);
            } else if (!sel_.contains(hit)) {
                sel_ = {hit};
                sel_curves_.clear();
            }
            // Dragging a picked key moves the selection, as with the reference's move tool.
            mode_ = Mode::Move;
            drag_applied_ = false;
            axis_lock_ = shift ? -1 : 0;
            beginMove();
            emit selectionChanged();
            update();
            return;
        }
        if (sel_curve_) {
            int ci = curve_at(e->position());
            if (ci >= 0) {
                QString name = curves_[ci].curve;
                QSet<QPair<int, int>> curveKeys;
                for (int ki = 0; ki < curves_[ci].keys.size(); ++ki) curveKeys.insert({ci, ki});
                if (shift || ctrl) {
                    bool allSelected = sel_curves_.contains(name) && !curveKeys.isEmpty();
                    for (const auto& key : curveKeys) allSelected = allSelected && sel_.contains(key);
                    if (allSelected) {
                        for (const auto& key : curveKeys) sel_.remove(key);
                        sel_curves_.remove(name);
                    } else {
                        for (const auto& key : curveKeys) sel_.insert(key);
                        sel_curves_.insert(name);
                    }
                } else {
                    // Clicking a curve selects every keyframe on it.
                    sel_ = curveKeys;
                    sel_curves_ = {name};
                }
                emit selectionChanged();
                update();
                return;
            }
        }
        mode_ = Mode::Marquee;
        update();
    } else if (e->button() == Qt::MiddleButton && !sel_.isEmpty()) {
        mode_ = Mode::Move;
        drag_applied_ = false;
        axis_lock_ = (e->modifiers() & Qt::ShiftModifier) ? -1 : 0;
        beginMove();
    }
    if (mode_ == Mode::Pan || mode_ == Mode::Zoom) {
        drag_view_ = view_state();
        drag_view_valid_ = true;
    }
}

void CurveCanvas::apply_drag(QPointF to, bool final) {
    QPointF d = to - press_;
    if (axis_lock_ == -1 && QLineF(press_, to).length() > 4) axis_lock_ = std::abs(d.x()) > std::abs(d.y()) ? 1 : 2;
    double dt = d.x() * tpp_;
    double dv = -d.y() * vpp_;
    bool snapped_to_selection = false;
    if (snap_time_to_sel_ && drag_anchor_valid_ && std::abs(dt) > 1e-9) {
        // Snap the dragged anchor to a key that is not part of the drag; the rest keep their spacing.
        const double target = drag_anchor_t_ + dt;
        double best = target, bd = 1e300;
        for (int ci = 0; ci < curves_.size(); ++ci) {
            if (!curves_[ci].visible) continue;
            for (int ki = 0; ki < curves_[ci].keys.size(); ++ki) {
                if (sel_.contains({ci, ki})) continue;
                double kt = curves_[ci].keys[ki][0];
                double dist = std::abs(kt - target);
                if (dist < bd) bd = dist, best = kt;
            }
        }
        if (bd < 0.5) {
            dt += best - target;
            snapped_to_selection = true;
        }
    }
    if (time_snap_ && !snapped_to_selection) {
        if (drag_anchor_valid_) dt = std::round(drag_anchor_t_ + dt) - drag_anchor_t_;
        else dt = std::round(dt);
    }
    if (value_snap_) {
        if (drag_anchor_valid_) dv = std::round(drag_anchor_v_ + dv) - drag_anchor_v_;
        else dv = std::round(dv);
    }
    // Constraints and view modes.
    if (drag_constraint_ == 1 || axis_lock_ == 1) dv = 0;
    if (drag_constraint_ == 2 || axis_lock_ == 2) dt = 0;
    if (display_ != CurveDisplay::Absolute) dv = 0;
    if (drag_applied_) aztek_retract();
    drag_applied_ = false;
    if (dt == 0 && std::abs(dv) < 1e-12) {
        Host::get()->poke();
        return;
    }
    QJsonArray keys;
    const QList<QPair<QString, int>> indices = drag_key_indices_.isEmpty() ? editable_selected_keys() : drag_key_indices_;
    for (const auto& k : indices) keys.append(QJsonArray{k.first, k.second});
    if (keys.isEmpty()) {
        Host::get()->poke();
        return;
    }
    pending_sel_times_.clear();
    for (const auto& kt : drag_sel_times_) pending_sel_times_.append({kt.first, kt.second + dt});
    if (pending_sel_times_.isEmpty()) {
        for (const auto& k : indices)
            for (const CurveView& c : curves_)
                if (c.curve == k.first && !c.locked && k.second < c.keys.size()) pending_sel_times_.append({k.first, c.keys[k.second][0] + dt});
    }
    pending_sel_active_ = true;
    QJsonObject call{{"keys", keys}, {"timeOffset", dt}, {"valueOffset", dv}};
    QJsonValue r = final ? exec("editKeys", call) : exec_quiet("editKeys", call);
    drag_applied_ = !r.isUndefined() && !final;
    // Draw the preview straight away from the offsets; the next refresh brings the real curves.
    emit keysChanged();
    pending_sel_active_ = false;
    pending_sel_times_.clear();
}

void CurveCanvas::mouseMoveEvent(QMouseEvent* e) {
    QPointF pos = e->position();
    QPointF d = pos - last_;
    switch (mode_) {
    case Mode::Pan:
        t0_ -= d.x() * tpp_;
        v0_ += d.y() * vpp_;
        update();
        break;
    case Mode::Zoom: {
        double fx = std::exp(-d.x() * 0.01), fy = std::exp(d.y() * 0.01);
        QPointF c = to_graph(press_);
        tpp_ *= fx, vpp_ *= fy;
        t0_ = c.x() - press_.x() * tpp_;
        v0_ = c.y() + (press_.y() - plot_top()) * vpp_;
        update();
        break;
    }
    case Mode::Marquee: update(); break;
    case Mode::Move: apply_drag(pos, false); break;
    case Mode::Handle: apply_handle(pos, false); break;
    case Mode::Scrub: emit timeDragged(std::round(to_graph(pos).x())); break;
    case Mode::None:
        if (pre_select_) {
            auto hk = key_at(pos);
            int hc = hk.first < 0 ? curve_at(pos) : -1;
            if (hk != hover_key_ || hc != hover_curve_) {
                hover_key_ = hk;
                hover_curve_ = hc;
                update();
            }
        }
        break;
    }
    last_ = pos;
}

void CurveCanvas::mouseReleaseEvent(QMouseEvent* e) {
    if (mode_ == Mode::Pan || mode_ == Mode::Zoom) {
        if (drag_view_valid_) {
            ViewState old = drag_view_;
            ViewState now = view_state();
            if (old.t0 != now.t0 || old.v0 != now.v0 || old.tpp != now.tpp || old.vpp != now.vpp) {
                push_view(old);
                view_touched_ = true;
            }
        }
        drag_view_valid_ = false;
    } else if (mode_ == Mode::Marquee) {
        QRectF r = QRectF(press_, e->position()).normalized();
        bool shift = e->modifiers() & Qt::ShiftModifier, ctrl = e->modifiers() & Qt::ControlModifier;
        if (!shift && !ctrl) {
            sel_.clear();
            sel_curves_.clear();
        }
        if (sel_key_) {
            for (int ci = 0; ci < curves_.size(); ++ci) {
                if (!curves_[ci].visible) continue;
                for (int ki = 0; ki < curves_[ci].keys.size(); ++ki) {
                    auto& k = curves_[ci].keys[ki];
                    if (!r.contains(curve_point(ci, k[0], k[1]))) continue;
                    if (ctrl) sel_.remove({ci, ki});
                    else if (shift && sel_.contains({ci, ki})) sel_.remove({ci, ki});
                    else sel_.insert({ci, ki});
                }
            }
        }
        emit selectionChanged();
    } else if (mode_ == Mode::Handle) {
        if (drag_applied_) {
            aztek_retract();
            drag_applied_ = false;
            apply_handle(e->position(), true);
        }
        handle_ = {-1, -1, 0};
    } else if (mode_ == Mode::Move) {
        bool was = drag_applied_;
        if (was) {
            aztek_retract();
            drag_applied_ = false;
            apply_drag(e->position(), true);
        }
    }
    mode_ = Mode::None;
    drag_sel_times_.clear();
    drag_key_indices_.clear();
    drag_anchor_valid_ = false;
    update();
}

void CurveCanvas::wheelEvent(QWheelEvent* e) {
    double f = std::exp(-e->angleDelta().y() / 120.0 * 0.15);
    QPointF at = e->position();
    QPointF c = to_graph(at);
    double oldTpp = tpp_, oldT0 = t0_, oldVpp = vpp_, oldV0 = v0_;
    tpp_ *= f, vpp_ *= f;
    t0_ = c.x() - at.x() * tpp_;
    v0_ = c.y() + (at.y() - plot_top()) * vpp_;
    push_view({oldT0, oldV0, oldTpp, oldVpp});
    view_touched_ = true;
    update();
}

void CurveCanvas::nudge_keys(double frames) {
    QJsonArray keys;
    const auto editable = editable_selected_keys();
    for (auto& k : editable) keys.append(QJsonArray{k.first, k.second});
    if (keys.isEmpty()) return;
    pending_sel_times_.clear();
    for (auto [ci, ki] : sel_) {
        if (ci < curves_.size() && !curves_[ci].locked && ki < curves_[ci].keys.size())
            pending_sel_times_.append({curves_[ci].curve, curves_[ci].keys[ki][0] + frames});
    }
    pending_sel_active_ = true;
    exec("editKeys", QJsonObject{{"keys", keys}, {"timeOffset", frames}});
    emit keysChanged();
    pending_sel_active_ = false;
    pending_sel_times_.clear();
}

// Stretches the selected keys in time about the first of them.
void CurveCanvas::retime_keys(double factor) {
    QList<QPair<QString, double>> keys;
    for (auto [ci, ki] : sel_) {
        if (ci < curves_.size() && !curves_[ci].locked && ki < curves_[ci].keys.size())
            keys.append({curves_[ci].curve, curves_[ci].keys[ki][0]});
    }
    if (keys.isEmpty()) return;
    double pivot = keys[0].second;
    for (auto& k : keys) pivot = qMin(pivot, k.second);
    pending_sel_times_.clear();
    for (auto& k : keys) pending_sel_times_.append({k.first, pivot + (k.second - pivot) * factor});
    pending_sel_active_ = true;
    ask("selectKey", QJsonObject{{"clear", true}});
    for (auto& k : keys) ask("selectKey", QJsonObject{{"args", QJsonArray{k.first}}, {"addTo", true}, {"time", k.second}});
    QJsonArray curveNames;
    QSet<QString> seen;
    for (auto& k : keys)
        if (!seen.contains(k.first)) { seen.insert(k.first); curveNames.append(k.first); }
    exec("scaleKey", QJsonObject{{"args", curveNames}, {"selected", true}, {"timeScale", factor}, {"timePivot", pivot}});
    emit keysChanged();
    pending_sel_active_ = false;
    pending_sel_times_.clear();
}

void CurveCanvas::focusOutEvent(QFocusEvent* e) {
    marking_held_ = false;
    QWidget::focusOutEvent(e);
}

void CurveCanvas::keyReleaseEvent(QKeyEvent* e) {
    if (e->key() == Qt::Key_S && !e->isAutoRepeat()) marking_held_ = false;
    QWidget::keyReleaseEvent(e);
}

void CurveCanvas::keyPressEvent(QKeyEvent* e) {
    if (e->key() == Qt::Key_S && e->modifiers() == Qt::ShiftModifier) {
        marking_held_ = true;
        return;
    }
    bool alt = e->modifiers() & Qt::AltModifier;
    switch (e->key()) {
    case Qt::Key_F: frame(!sel_.isEmpty()); return;
    case Qt::Key_A: frame(false); return;
    case Qt::Key_T: center_time(time_); return;
    // Retiming: [ and ] move the selected keys a frame, with Alt they stretch or squeeze in time.
    case Qt::Key_BracketLeft:
        if (alt) retime_keys(0.9);
        else nudge_keys(-1);
        return;
    case Qt::Key_BracketRight:
        if (alt) retime_keys(1.1);
        else nudge_keys(1);
        return;
    case Qt::Key_Delete:
    case Qt::Key_Backspace: {
        QJsonArray keys;
        for (auto& k : editable_selected_keys()) keys.append(QJsonArray{k.first, k.second});
        if (keys.isEmpty()) return;
        QSet<QPair<int, int>> lockedSel;
        for (auto [ci, ki] : sel_)
            if (ci < curves_.size() && curves_[ci].locked) lockedSel.insert({ci, ki});
        exec("editKeys", QJsonObject{{"keys", keys}, {"delete", true}});
        sel_ = lockedSel;
        emit keysChanged();
        return;
    }
    default: QWidget::keyPressEvent(e);
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Menus with option boxes, as the reference draws them at the right of an entry.

class GraphMenu : public QMenu {
public:
    explicit GraphMenu(const QString& title, QWidget* parent = nullptr) : QMenu(title, parent) { setToolTipsVisible(true); }
    explicit GraphMenu(QWidget* parent = nullptr) : QMenu(parent) { setToolTipsVisible(true); }
protected:
    void paintEvent(QPaintEvent* e) override {
        QMenu::paintEvent(e);
        QPainter p(this);
        for (QAction* a : actions()) {
            if (!a->property("optionBox").toBool() || !a->isVisible()) continue;
            QRect r = actionGeometry(a);
            if (!r.isValid() || r.isEmpty()) continue;
            QColor c = a->isEnabled() ? palette().color(QPalette::Text) : palette().color(QPalette::Disabled, QPalette::Text);
            QRectF box(r.right() - 21, r.center().y() - 4.5, 9, 9);
            p.setPen(QPen(c, 1.1));
            p.setBrush(palette().color(QPalette::Window).lighter(112));
            p.drawRect(box);
        }
    }
};

static GraphMenu* sub_menu(QMenu* parent, const QString& title) {
    auto* m = new GraphMenu(title, parent);
    parent->addMenu(m);
    return m;
}

static void section_label(QMenu* m, const QString& text) {
    QAction* a = m->addAction(text);
    a->setEnabled(false);
    QFont f = m->font();
    f.setItalic(true);
    f.setPointSizeF(qMax(7.0, f.pointSizeF() - 1.0));
    a->setFont(f);
    a->setProperty("section", true);
}

static QAction* check_action(QMenu* m, const QString& text, bool checked, std::function<void(bool)> fn, const QString& tip = {}) {
    QAction* a = m->addAction(text);
    a->setCheckable(true);
    a->setChecked(checked);
    if (!tip.isEmpty()) a->setToolTip(tip);
    QObject::connect(a, &QAction::toggled, m, [fn = std::move(fn)](bool on) { if (fn) fn(on); });
    return a;
}

static QAction* opt_action(QMenu* m, const QString& text, std::function<void()> fn, const QString& tip = {}) {
    QAction* a = m->addAction(text);
    a->setProperty("optionBox", true);
    if (!tip.isEmpty()) a->setToolTip(tip);
    if (fn) QObject::connect(a, &QAction::triggered, m, [fn = std::move(fn)] { fn(); });
    return a;
}

static QAction* plain_action(QMenu* m, const QString& text, std::function<void()> fn, const QString& tip = {}) {
    QAction* a = m->addAction(text);
    if (!tip.isEmpty()) a->setToolTip(tip);
    if (fn) QObject::connect(a, &QAction::triggered, m, [fn = std::move(fn)] { fn(); });
    return a;
}

static QAction* unavailable(QMenu* m, const QString& text, bool option_box = false, bool checkable = false, bool checked = false) {
    QAction* a = m->addAction(text);
    a->setEnabled(false);
    a->setToolTip("Not implemented yet");
    if (option_box) a->setProperty("optionBox", true);
    if (checkable) {
        a->setCheckable(true);
        a->setChecked(checked);
    }
    return a;
}

// ---------------------------------------------------------------------------------------------------------------------
// Left panel: the object and animated channel list, painted as the reference's outliner.

struct GraphChannel {
    QString curve, label, plug, channel, node, attrName, suffix, curveType;
    QColor color;
    int component = -1;
    bool locked = false, muted = false, pinned = false;
    bool keyable = true, userDefined = false, hidden = false, drivenKey = false;
};

struct GraphObject {
    QString path, name, type;
    QStringList shapes, shapeTypes, animatedShapes;
    QVector<GraphChannel> channels;
    QSet<QString> keyableAttrs, visibleAttrs, userDefinedAttrs, hiddenAttrs;
};

namespace {

constexpr int kRowH = 18;

QString shape_name(const QString& path) { return path.section('|', -1); }

QString type_phrase(const QString& type) {
    if (type == "transform") return "transform (kTransform)";
    if (type == "mesh") return "mesh (kMesh)";
    if (type == "joint") return "joint (kJoint)";
    if (type == "camera") return "camera (kCamera)";
    if (type.isEmpty()) return "node (kNode)";
    QString cap = type;
    if (!cap.isEmpty()) cap[0] = cap[0].toUpper();
    return type + " (k" + cap + ")";
}

bool object_matches_kind(const GraphObject& o, const QString& kind) {
    auto any = [&](const std::function<bool(const QString&)>& f) {
        if (f(o.type)) return true;
        for (const QString& t : o.shapeTypes)
            if (f(t)) return true;
        return false;
    };
    if (kind == "asset") return o.type.contains("asset", Qt::CaseInsensitive) || o.type == "container";
    if (kind == "geometry") return any([](const QString& t) { return t == "mesh" || t.startsWith("nurbs") || t.contains("subdiv") || t == "lattice" || t == "camera"; });
    if (kind == "nurbs") return any([](const QString& t) { return t.startsWith("nurbs"); });
    if (kind == "polygon") return any([](const QString& t) { return t == "mesh" || t.startsWith("poly") || t.contains("subdiv"); });
    if (kind == "subdiv") return any([](const QString& t) { return t.contains("subdiv"); });
    if (kind == "gpuCache") return any([](const QString& t) { return t == "gpuCache"; });
    if (kind == "cameras") return any([](const QString& t) { return t == "camera"; });
    if (kind == "joints") return any([](const QString& t) { return t == "joint"; });
    if (kind == "ikHandles") return any([](const QString& t) { return t == "ikHandle" || t == "ikEffector"; });
    if (kind == "characters") return any([](const QString& t) { return t == "character" || t.startsWith("hik"); });
    if (kind == "clips") return any([](const QString& t) { return t.contains("clip", Qt::CaseInsensitive); });
    if (kind == "sets") return any([](const QString& t) { return t == "objectSet"; });
    if (kind == "mash") return any([](const QString& t) { return t.startsWith("MASH") || t.contains("mash", Qt::CaseInsensitive); });
    return false;
}

bool channel_matches_kind(const GraphObject& o, const GraphChannel& c, const QString& kind) {
    QString base = c.attrName;
    if (kind == "keyable") return c.keyable;
    if (kind == "scale") return base.startsWith("scale");
    if (kind == "rotate") return base.startsWith("rotate");
    if (kind == "translate") return base.startsWith("translate");
    if (kind == "srt") return base.startsWith("scale") || base.startsWith("rotate") || base.startsWith("translate");
    if (kind == "hidden") return c.hidden || (!c.keyable && !o.visibleAttrs.contains(base));
    if (kind == "animCurve") return !c.drivenKey;
    if (kind == "drivenKey") return c.drivenKey;
    if (kind == "userDefined") return c.userDefined || o.userDefinedAttrs.contains(base);
    return false;
}

} // namespace

class SearchBar : public QWidget {
    Q_OBJECT
public:
    explicit SearchBar(QWidget* parent = nullptr) : QWidget(parent) {
        setObjectName("graphSearchBar");
        setFixedHeight(28);
        setMinimumWidth(0);
        edit_ = new QLineEdit(this);
        edit_->setMinimumWidth(0);
        edit_->setPlaceholderText("Search...");
        edit_->setObjectName("graphSearchEdit");
        QFont f = edit_->font();
        f.setPointSizeF(qMax(8.0, f.pointSizeF()));
        edit_->setFont(f);
        connect(edit_, &QLineEdit::textChanged, this, &SearchBar::searchChanged);
        connect(edit_, &QLineEdit::returnPressed, this, [this] {
            QString t = edit_->text().trimmed();
            if (!t.isEmpty()) {
                recent_.removeAll(t);
                recent_.prepend(t);
                while (recent_.size() > 8) recent_.removeLast();
                QSettings().setValue("graphEditor/recentSearches", recent_);
            }
            emit committed(t);
        });
        recent_ = QSettings().value("graphEditor/recentSearches").toStringList();
    }
    QLineEdit* edit() const { return edit_; }
    void focus_search() {
        edit_->setFocus();
        edit_->selectAll();
    }
protected:
    void resizeEvent(QResizeEvent*) override {
        edit_->setGeometry(28, 4, qMax(20, width() - 54), height() - 8);
    }
    void paintEvent(QPaintEvent*) override {
        QPainter p(this);
        p.setRenderHint(QPainter::Antialiasing, true);
        const bool classic = classic_theme();
        p.fillRect(rect(), classic ? QColor(55, 55, 55) : theme_color("chrome"));
        // The filter icon at the left of the field.
        QColor c = classic ? QColor(126, 126, 126) : theme_color("dim");
        p.setPen(QPen(c, 1.1));
        p.setBrush(Qt::NoBrush);
        QRectF r(7, height() / 2.0 - 8, 16, 16);
        p.drawRect(r.adjusted(3, 3, -3, -3));
        auto tri = [&](QPointF a, QPointF b, QPointF d) { p.setBrush(c); p.setPen(Qt::NoPen); p.drawPolygon(QPolygonF({a, b, d})); };
        double cx = r.center().x(), cy = r.center().y();
        tri(QPointF(cx - 7, cy), QPointF(cx - 4, cy - 3), QPointF(cx - 4, cy + 3));
        tri(QPointF(cx + 7, cy), QPointF(cx + 4, cy - 3), QPointF(cx + 4, cy + 3));
        tri(QPointF(cx, cy - 7), QPointF(cx - 3, cy - 4), QPointF(cx + 3, cy - 4));
        tri(QPointF(cx, cy + 7), QPointF(cx - 3, cy + 4), QPointF(cx + 3, cy + 4));
        // The search-history arrow at the right.
        double ax = width() - 16, ay = height() / 2.0;
        p.setBrush(classic ? QColor(196, 196, 196) : theme_color("text"));
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({QPointF(ax - 5, ay - 2.5), QPointF(ax + 5, ay - 2.5), QPointF(ax, ay + 3.5)}));
    }
    void mousePressEvent(QMouseEvent* e) override {
        if (e->position().x() >= width() - 28) {
            GraphMenu menu(this);
            menu.addAction("Recent Searches")->setEnabled(false);
            for (const QString& s : recent_) {
                QAction* a = menu.addAction(s);
                connect(a, &QAction::triggered, this, [this, s] {
                    edit_->setText(s);
                    edit_->setFocus();
                    emit committed(s);
                });
            }
            if (recent_.isEmpty()) menu.addAction("No Recent Searches")->setEnabled(false);
            menu.addSeparator();
            menu.addAction("No Saved Searches")->setEnabled(false);
            menu.exec(mapToGlobal(QPoint(width() - 26, height())));
            return;
        }
        edit_->setFocus();
    }
    void mouseMoveEvent(QMouseEvent*) override {}
signals:
    void searchChanged(const QString& text);
    void committed(const QString& text);
private:
    QLineEdit* edit_ = nullptr;
    QStringList recent_;
};

class ChannelList : public QWidget {
    Q_OBJECT
public:
    explicit ChannelList(QWidget* parent = nullptr) : QWidget(parent) {
        setObjectName("graphChannelList");
        setMouseTracking(true);
        setFocusPolicy(Qt::ClickFocus);
        setMinimumWidth(0);
        vbar_ = new QScrollBar(Qt::Vertical, this);
        vbar_->setFixedWidth(12);
        vbar_->setObjectName("graphScroll");
        vbar_->setSingleStep(kRowH);
        connect(vbar_, &QScrollBar::valueChanged, this, [this](int v) {
            scroll_ = v;
            update();
        });
        show_shapes_ = true;
        show_pins_ = true;
    }
    void set_objects(const QVector<GraphObject>& objs) {
        objects_ = objs;
        QSet<QString> live;
        for (const GraphObject& o : objects_)
            for (const GraphChannel& c : o.channels) live.insert(c.curve);
        selected_.intersect(live);
        pinned_.intersect(live);
        // Remove expansion state of objects that went away.
        QSet<QString> paths;
        for (const GraphObject& o : objects_) paths.insert(o.path);
        for (auto it = collapsedAttrs_.begin(); it != collapsedAttrs_.end();) {
            if (paths.contains(*it)) ++it; else it = collapsedAttrs_.erase(it);
        }
        for (auto it = expandedChildren_.begin(); it != expandedChildren_.end();) {
            if (paths.contains(*it)) ++it; else it = expandedChildren_.erase(it);
        }
        rebuild_rows();
        update();
    }
    void set_selected(const QSet<QString>& sel) {
        if (selected_ == sel) return;
        selected_ = sel;
        rebuild_rows();
        update();
    }
    void set_pinned(const QSet<QString>& pins) {
        if (pinned_ == pins) return;
        pinned_ = pins;
        update();
    }
    void set_show_pins(bool on) { show_pins_ = on; update(); }
    void set_selected_key_curves(const QSet<QString>& curves) {
        if (key_curves_ == curves) return;
        key_curves_ = curves;
        update();
    }
    void set_show_shapes(bool on) {
        show_shapes_ = on;
        if (!on) expandedChildren_.clear();
        rebuild_rows();
        update();
    }
    void set_show_animated_shapes(int mode) {
        if (shape_mode_ == mode) return;
        shape_mode_ = mode;
        rebuild_rows();
        update();
    }
    void set_theme(int theme) { theme_ = theme; update(); }
    void set_object_filters(const QSet<QString>& kinds, bool invert) {
        object_filters_ = kinds;
        invert_ = invert;
        rebuild_rows();
        update();
    }
    void set_attr_filters(const QSet<QString>& attrs, bool invert) {
        attr_filters_ = attrs;
        invert_ = invert;
        rebuild_rows();
        update();
    }
    void set_search(const QString& text) {
        const QString trimmed = text.trimmed();
        if (search_ == trimmed) return;
        search_ = trimmed;
        rebuild_rows();
        update();
    }
    void collapse_all_attributes() {
        for (const GraphObject& o : objects_) collapsedAttrs_.insert(o.path);
        rebuild_rows();
        update();
    }
    void expand_all_attributes() {
        collapsedAttrs_.clear();
        rebuild_rows();
        update();
    }
    void expand_children_of(const QString& path) {
        expandedChildren_.insert(path);
        rebuild_rows();
        update();
    }
    void collapse_children_of(const QString& path) {
        expandedChildren_.remove(path);
        rebuild_rows();
        update();
    }
    QSet<QString> selected_curves() const { return selected_; }
    QStringList object_paths() const {
        QStringList out;
        for (const GraphObject& o : objects_) out << o.path;
        return out;
    }
    QStringList selected_object_paths() const {
        QStringList out;
        for (const GraphObject& o : objects_) {
            for (const GraphChannel& c : o.channels)
                if (selected_.contains(c.curve)) { out << o.path; break; }
        }
        return out;
    }
    void select_curves(const QSet<QString>& curves) {
        selected_ = curves;
        rebuild_rows();
        update();
        emit selectionChanged();
    }
    void clear_selection() {
        selected_.clear();
        update();
        emit selectionChanged();
    }
    bool has_pinned(const QString& curve) const { return pinned_.contains(curve); }
signals:
    void selectionChanged();
    void emptyClicked();
    void lockToggled(const QString& plug, bool locked);
    void muteToggled(const QString& plug, bool muted);
    void pinToggled(const QString& curve, bool pinned);
    void contextRequested(const QPoint& globalPos, const QString& objectPath);
protected:
    struct Row {
        enum Kind { Object, Channel, Child } kind;
        int oi = -1, ci = -1;
        QString path;
    };
    int content_width() const { return qMax(0, width() - vbar_->width()); }
    int row_top(int idx) const { return idx * kRowH - scroll_; }
    int row_at(int y) const {
        int idx = (y + scroll_) / kRowH;
        if (idx < 0 || idx >= rows_.size()) return -1;
        return idx;
    }
    enum Part { None, Pin, Lock, Mute, CollapseAttrs, Children, HeaderLock, HeaderMute };
    Part part_at(int row, const QPoint& pos, int& oi, int& ci) const {
        oi = ci = -1;
        if (row < 0 || row >= rows_.size()) return None;
        const Row& r = rows_[row];
        int cy = row_top(row) + kRowH / 2;
        int x = pos.x();
        if (r.kind == Row::Object) {
            oi = r.oi;
            if (x >= 3 && x <= 22 && std::abs(pos.y() - cy) <= 8) return CollapseAttrs;
            if (x > 22 && x <= 38 && std::abs(pos.y() - cy) <= 8) return Children;
            if (x >= content_width() - 44 && x < content_width() - 24) return HeaderLock;
            if (x >= content_width() - 24 && x < content_width()) return HeaderMute;
        } else if (r.kind == Row::Channel) {
            oi = r.oi; ci = r.ci;
            if (x >= 26 && x <= 62 && std::abs(pos.y() - cy) <= 9) return Pin;
            if (x >= content_width() - 44 && x < content_width() - 24) return Lock;
            if (x >= content_width() - 24 && x < content_width()) return Mute;
        }
        return None;
    }
    bool object_filtered(const GraphObject& o) const {
        if (object_filters_.isEmpty()) return true;
        bool matchObj = false;
        for (const QString& k : object_filters_)
            if (object_matches_kind(o, k)) { matchObj = true; break; }
        return invert_ ? !matchObj : matchObj;
    }
    bool channel_listed(const GraphObject& o, const GraphChannel& c, bool objSearch) const {
        bool chSearch = objSearch || c.label.contains(search_, Qt::CaseInsensitive) || c.channel.contains(search_, Qt::CaseInsensitive);
        if (!chSearch) return false;
        bool attrOk = attr_filters_.isEmpty();
        if (!attrOk) {
            for (const QString& k : attr_filters_)
                if (channel_matches_kind(o, c, k)) { attrOk = true; break; }
            if (invert_) attrOk = !attrOk;
        }
        return attrOk;
    }
    void rebuild_rows() {
        rows_.clear();
        for (int oi = 0; oi < objects_.size(); ++oi) {
            const GraphObject& o = objects_[oi];
            if (!object_filtered(o)) continue;
            bool objSearch = search_.isEmpty() || o.name.contains(search_, Qt::CaseInsensitive) || o.path.contains(search_, Qt::CaseInsensitive);
            bool attrsExpanded = !collapsedAttrs_.contains(o.path);
            QVector<int> visibleChannels;
            for (int ci = 0; ci < o.channels.size(); ++ci)
                if (channel_listed(o, o.channels[ci], objSearch)) visibleChannels.append(ci);
            if (!search_.isEmpty() && !objSearch && visibleChannels.isEmpty()) continue;
            rows_.append({Row::Object, oi, -1, o.path});
            if (attrsExpanded)
                for (int ci : visibleChannels) rows_.append({Row::Channel, oi, ci, o.channels[ci].curve});
            if (show_shapes_ && shape_mode_ != 2 && expandedChildren_.contains(o.path)) {
                const int count = shape_mode_ == 1 ? qMin(1, int(o.animatedShapes.size())) : int(o.animatedShapes.size());
                for (int si = 0; si < count; ++si) rows_.append({Row::Child, oi, -1, o.animatedShapes[si]});
            }
        }
        int total = rows_.size() * kRowH;
        int vh = qMax(0, height());
        vbar_->setRange(0, qMax(0, total - vh));
        vbar_->setPageStep(qMax(kRowH, vh));
        vbar_->setVisible(total > vh);
        if (scroll_ > vbar_->maximum()) scroll_ = vbar_->maximum();
        vbar_->setValue(scroll_);
    }
    void resizeEvent(QResizeEvent*) override {
        vbar_->setGeometry(width() - 12, 0, 12, height());
        rebuild_rows();
    }
    void wheelEvent(QWheelEvent* e) override {
        if (!vbar_->isVisible()) return;
        vbar_->setValue(vbar_->value() - int(e->angleDelta().y() / 120.0 * kRowH * 3));
    }
    void paintEvent(QPaintEvent*) override {
        QPainter p(this);
        p.setRenderHint(QPainter::Antialiasing, true);
        // Classic keeps its reference dark/light presets; other Aztek themes take the outliner colours from the theme.
        const bool classic = classic_theme();
        const bool light = classic ? theme_ == 1 : !active_theme().dark();
        const QColor bg = classic ? (light ? QColor(232, 232, 232) : QColor(55, 55, 55)) : palette().color(QPalette::Base);
        const QColor objBg = classic ? (light ? QColor(204, 214, 226) : QColor(65, 77, 90)) : theme_color("alt");
        const QColor objHover = classic ? (light ? QColor(180, 199, 219) : QColor(72, 88, 103)) : theme_color("hover");
        const QColor rowHover = classic ? (light ? QColor(218, 224, 232) : QColor(43, 43, 43)) : theme_color("hover");
        const QColor nameColor = classic ? (light ? QColor(28, 32, 37) : QColor(226, 229, 232)) : palette().color(QPalette::WindowText);
        const QColor iconColor = classic ? (light ? QColor(58, 62, 68) : QColor(214, 214, 214)) : theme_color("text");
        const QColor treeColor = classic ? (light ? QColor(118, 122, 126) : QColor(150, 150, 150)) : theme_color("dim");
        const QColor shapeColor = classic ? (light ? QColor(48, 52, 58) : QColor(212, 214, 216)) : theme_color("text");
        const QColor edgeColor = classic ? (light ? QColor(198, 202, 208) : QColor(34, 34, 34)) : theme_color("border");
        const QColor selBg = classic ? QColor(82, 133, 166) : palette().color(QPalette::Highlight);
        const QColor selFg = classic ? QColor(235, 244, 250) : palette().color(QPalette::HighlightedText);
        const QColor iconDim = classic ? (light ? QColor(70, 74, 80) : QColor(198, 200, 202)) : theme_color("text");
        const QColor lockOff = classic ? (light ? QColor(150, 154, 160) : QColor(165, 165, 165)) : theme_color("disabled");
        p.fillRect(rect(), bg);
        int cw = content_width();
        QFont base = font();
        base.setPointSizeF(8.5);
        QFont italic = base;
        italic.setItalic(true);
        QFont header = base;
        header.setBold(false);
        int first = qMax(0, scroll_ / kRowH);
        int last = qMin(rows_.size() - 1, (scroll_ + height()) / kRowH);
        for (int idx = first; idx <= last; ++idx) {
            const Row& r = rows_[idx];
            int y = row_top(idx);
            QRectF rowRect(0, y, cw, kRowH);
            const GraphObject& o = objects_[r.oi];
            p.setFont(base);
            if (r.kind == Row::Object) {
                bool hov = idx == hover_row_;
                p.fillRect(rowRect, hov ? objHover : objBg);
                // Collapse/expand attributes and children buttons.
                QPointF c1(14, y + kRowH / 2.0), c2(29, y + kRowH / 2.0);
                bool attrsExpanded = !collapsedAttrs_.contains(o.path);
                bool childrenExpanded = expandedChildren_.contains(o.path);
                p.setPen(QPen(classic ? (light ? QColor(112, 118, 126) : QColor(175, 180, 184)) : theme_color("dim"), 1.1));
                p.setBrush(classic ? (light ? QColor(226, 230, 235) : QColor(48, 54, 60)) : theme_color("alt"));
                p.drawEllipse(c1, 5.2, 5.2);
                p.drawLine(QPointF(c1.x() - 2.6, c1.y()), QPointF(c1.x() + 2.6, c1.y()));
                if (!attrsExpanded) p.drawLine(QPointF(c1.x(), c1.y() - 2.6), QPointF(c1.x(), c1.y() + 2.6));
                p.setBrush(classic ? (light ? QColor(218, 222, 228) : QColor(78, 88, 98)) : theme_color("hover"));
                p.drawRect(QRectF(c2.x() - 5, c2.y() - 5, 10, 10));
                p.drawLine(QPointF(c2.x() - 2.6, c2.y()), QPointF(c2.x() + 2.6, c2.y()));
                if (!childrenExpanded) p.drawLine(QPointF(c2.x(), c2.y() - 2.6), QPointF(c2.x(), c2.y() + 2.6));
                // Transform icon.
                QRectF ib(38, y + 4, 11, 10);
                p.setPen(QPen(iconColor, 1.1));
                p.setBrush(Qt::NoBrush);
                p.drawRect(ib.adjusted(0.5, 0.5, -5.5, -2.5));
                p.setBrush(QColor(226, 92, 62));
                p.setPen(Qt::NoPen);
                p.drawPolygon(QPolygonF({QPointF(ib.left() + 4, ib.top() + 3.5), QPointF(ib.right(), ib.center().y() + 0.5), QPointF(ib.left() + 4, ib.bottom() - 1.5)}));
                // Name.
                p.setFont(header);
                p.setPen(nameColor);
                QRectF nr(56, y, qMax(10, cw - 56 - 46), kRowH);
                QString name = p.fontMetrics().elidedText(o.name, Qt::ElideRight, int(nr.width()));
                p.drawText(nr, Qt::AlignVCenter | Qt::AlignLeft, name);
                // Aggregate lock / mute indicators.
                bool anyLocked = false, anyMuted = false;
                for (const GraphChannel& c : o.channels) { anyLocked |= c.locked; anyMuted |= c.muted; }
                bool showLock = anyLocked || hov;
                bool showMute = anyMuted || hov;
                auto draw_lock = [&](double cx, double cy, bool on) {
                    QColor c = on ? nameColor : (classic ? (light ? QColor(105, 110, 116) : QColor(200, 200, 200)) : theme_color("dim"));
                    p.setPen(QPen(c, 1.2));
                    p.setBrush(Qt::NoBrush);
                    p.drawArc(QRectF(cx - 3.5, cy - 6, 7, 8), 0, 180 * 16);
                    p.setBrush(on ? nameColor : (classic ? (light ? QColor(145, 150, 156) : QColor(160, 160, 160)) : theme_color("disabled")));
                    p.drawRoundedRect(QRectF(cx - 4.5, cy - 2, 9, 7), 1.2, 1.2);
                    p.setPen(QPen(bg, 1.1));
                    p.drawLine(QPointF(cx, cy + 0.2), QPointF(cx, cy + 2.8));
                };
                auto draw_mute = [&](double cx, double cy, bool on) {
                    QColor c = on ? nameColor : (classic ? (light ? QColor(105, 110, 116) : QColor(200, 200, 200)) : theme_color("dim"));
                    p.setPen(QPen(c, 1.3));
                    p.setBrush(Qt::NoBrush);
                    p.drawEllipse(QPointF(cx, cy), 5.2, 5.2);
                    p.drawLine(QPointF(cx - 3.6, cy + 3.6), QPointF(cx + 3.6, cy - 3.6));
                };
                if (showLock) draw_lock(cw - 34, y + kRowH / 2.0, anyLocked);
                if (showMute) draw_mute(cw - 13, y + kRowH / 2.0, anyMuted);
            } else if (r.kind == Row::Channel) {
                const GraphChannel& c = o.channels[r.ci];
                bool selected = selected_.contains(c.curve);
                bool hov = idx == hover_row_;
                if (selected) p.fillRect(rowRect, selBg);
                else if (hov) p.fillRect(rowRect, rowHover);
                QColor fg = selected ? selFg : (light ? c.color.darker(150) : c.color);
                p.setFont(italic);
                p.setPen(fg);
                const int label_w = qMax(10, cw - 88 - 48);
                const QString label = p.fontMetrics().elidedText(c.label, Qt::ElideRight, label_w);
                p.drawText(QRectF(88, y, label_w, kRowH), Qt::AlignVCenter | Qt::AlignLeft, label);
                if (key_curves_.contains(c.curve)) {
                    // A dot between the pin and the name marks a curve with a selected keyframe.
                    const QPointF dot(76, y + kRowH / 2.0);
                    p.setPen(QPen(selected ? (classic ? QColor(36, 56, 70) : selBg) : (classic ? QColor(38, 38, 38) : theme_color("border")), 1));
                    p.setBrush(selected ? (classic ? QColor(244, 247, 250) : selFg) : (classic ? QColor(244, 247, 250) : theme_color("bright")));
                    p.drawEllipse(dot, 3.0, 3.0);
                }
                // The curve / pin icon.
                double cx = 39, cy = y + kRowH / 2.0;
                QColor ic = selected ? (classic ? QColor(225, 235, 242) : selFg) : iconDim;
                bool isPinned = pinned_.contains(c.curve);
                if (isPinned && show_pins_) {
                    p.setPen(Qt::NoPen);
                    p.setBrush(ic);
                    p.drawPolygon(QPolygonF({QPointF(cx - 5, cy - 6), QPointF(cx + 5, cy - 6), QPointF(cx + 2.5, cy - 1), QPointF(cx - 2.5, cy - 1)}));
                    p.setPen(QPen(ic, 1.4));
                    p.drawLine(QPointF(cx, cy - 1), QPointF(cx, cy + 6));
                } else {
                    p.setPen(Qt::NoPen);
                    p.setBrush(ic);
                    QPainterPath key;
                    key.moveTo(cx - 7, cy - 3.5);
                    key.lineTo(cx + 1, cy - 3.5);
                    key.lineTo(cx + 3, cy - 5.2);
                    key.lineTo(cx + 3, cy + 5.2);
                    key.lineTo(cx + 1, cy + 3.5);
                    key.lineTo(cx - 7, cy + 3.5);
                    key.closeSubpath();
                    p.drawPath(key);
                    p.setPen(QPen(ic, 1.8, Qt::SolidLine, Qt::RoundCap));
                    p.drawLine(QPointF(cx + 3, cy), QPointF(cx + 8, cy));
                }
                auto draw_lock = [&](double lx, double ly, bool locked) {
                    QColor lc = selected ? (classic ? QColor(235, 243, 250) : selFg) : iconDim;
                    p.setPen(QPen(lc, 1.2));
                    p.setBrush(Qt::NoBrush);
                    p.drawArc(QRectF(lx - 3.5, ly - 6, 7, 8), 0, 180 * 16);
                    p.setBrush(locked ? lc : lockOff);
                    p.drawRoundedRect(QRectF(lx - 4.5, ly - 2, 9, 7), 1.2, 1.2);
                    p.setPen(QPen(selected ? selBg : bg, 1.1));
                    p.drawLine(QPointF(lx, ly + 0.2), QPointF(lx, ly + 2.8));
                };
                auto draw_mute = [&](double lx, double ly, bool muted) {
                    QColor lc = selected ? (classic ? QColor(235, 243, 250) : selFg) : iconDim;
                    p.setPen(QPen(lc, 1.3));
                    p.setBrush(Qt::NoBrush);
                    p.drawEllipse(QPointF(lx, ly), 5.2, 5.2);
                    p.drawLine(QPointF(lx - 3.6, ly + 3.6), QPointF(lx + 3.6, ly - 3.6));
                };
                if (c.locked || hov) draw_lock(cw - 34, cy, c.locked);
                if (c.muted || hov) draw_mute(cw - 13, cy, c.muted);
            } else {
                // Shape child row.
                if (idx == hover_row_) p.fillRect(rowRect, rowHover);
                p.setPen(QPen(treeColor, 1));
                p.setBrush(Qt::NoBrush);
                double x = 32;
                p.drawLine(QPointF(x, y), QPointF(x, y + kRowH / 2.0));
                p.drawLine(QPointF(x, y + kRowH / 2.0), QPointF(x + 8, y + kRowH / 2.0));
                QPointF cc(x + 22, y + kRowH / 2.0);
                p.setBrush(classic ? (light ? QColor(70, 74, 80) : QColor(198, 200, 202)) : theme_color("text"));
                p.setPen(Qt::NoPen);
                for (double dx : {-3.5, 3.5})
                    for (double dy : {-3.5, 3.5})
                        p.drawPolygon(QPolygonF({cc + QPointF(dx, dy - 2.4), cc + QPointF(dx + 2.4, dy), cc + QPointF(dx, dy + 2.4), cc + QPointF(dx - 2.4, dy)}));
                p.setFont(base);
                p.setPen(shapeColor);
                p.drawText(QRectF(46, y, qMax(10, cw - 50), kRowH), Qt::AlignVCenter | Qt::AlignLeft, shape_name(r.path));
            }
            if (idx == hover_row_ && r.kind == Row::Channel) {
                // The hover row gets a subtle top/bottom edge, as the reference's rows do.
                p.setPen(edgeColor);
                p.drawLine(QPointF(0, y), QPointF(cw, y));
                p.drawLine(QPointF(0, y + kRowH - 1), QPointF(cw, y + kRowH - 1));
            }
        }
    }
    QSet<QString> curves_for_row(int r) const {
        QSet<QString> out;
        if (r < 0 || r >= rows_.size()) return out;
        const Row& row = rows_[r];
        if (row.oi < 0 || row.oi >= objects_.size()) return out;
        const GraphObject& o = objects_[row.oi];
        if (row.kind == Row::Channel) {
            if (row.ci >= 0 && row.ci < o.channels.size()) out.insert(o.channels[row.ci].curve);
        } else if (row.kind == Row::Object) {
            bool objSearch = search_.isEmpty() || o.name.contains(search_, Qt::CaseInsensitive) || o.path.contains(search_, Qt::CaseInsensitive);
            for (const GraphChannel& c : o.channels)
                if (channel_listed(o, c, objSearch)) out.insert(c.curve);
        }
        return out;
    }
    QSet<QString> curves_in_rows(int a, int b) const {
        QSet<QString> out;
        for (int r = qMax(0, a); r <= qMin(rows_.size() - 1, b); ++r)
            out.unite(curves_for_row(r));
        return out;
    }
    QString row_key(int r) const {
        if (r < 0 || r >= rows_.size()) return {};
        const Row& row = rows_[r];
        if (row.oi < 0 || row.oi >= objects_.size()) return {};
        if (row.kind == Row::Channel && row.ci >= 0 && row.ci < objects_[row.oi].channels.size())
            return "c:" + objects_[row.oi].channels[row.ci].curve;
        if (row.kind == Row::Object) return "o:" + objects_[row.oi].path;
        return {};
    }
    int anchor_row() const {
        if (selection_anchor_.isEmpty()) return -1;
        for (int i = 0; i < rows_.size(); ++i)
            if (row_key(i) == selection_anchor_) return i;
        return -1;
    }
    // Outliner selection: plain click picks one, Ctrl+click toggles, Shift+click picks the run from the last plain or
    // Ctrl click, and Ctrl+Shift+click adds that run.
    void select_row_click(int r, Qt::KeyboardModifiers mods) {
        QSet<QString> before = selected_;
        QSet<QString> picked = curves_for_row(r);
        bool shift = mods & Qt::ShiftModifier, ctrl = mods & Qt::ControlModifier;
        if (shift) {
            int a = anchor_row();
            if (a >= 0) {
                QSet<QString> run = curves_in_rows(qMin(a, r), qMax(a, r));
                if (shift_adds_range_) {
                    // A Ctrl+click left an anchor: Shift+click grows that anchor's run into the selection.
                    selected_ = shift_range_base_;
                    selected_.unite(run);
                } else if (ctrl) {
                    selected_.unite(run);
                } else {
                    selected_ = run;
                }
            } else if (ctrl) {
                selected_.unite(picked);
            } else {
                selected_ = picked;
                selection_anchor_ = row_key(r);
                shift_adds_range_ = false;
                shift_range_base_.clear();
            }
        } else if (ctrl) {
            bool allSelected = !picked.isEmpty();
            for (const QString& c : picked) allSelected = allSelected && selected_.contains(c);
            for (const QString& c : picked) {
                if (allSelected) selected_.remove(c);
                else selected_.insert(c);
            }
            selection_anchor_ = row_key(r);
            shift_adds_range_ = true;
            shift_range_base_ = selected_;
        } else {
            selected_ = picked;
            selection_anchor_ = row_key(r);
            shift_adds_range_ = false;
            shift_range_base_.clear();
        }
        if (selected_ != before) {
            update();
            emit selectionChanged();
        }
    }
    void apply_drag_selection(int row, Qt::KeyboardModifiers mods) {
        QSet<QString> result;
        bool shift = mods & Qt::ShiftModifier, ctrl = mods & Qt::ControlModifier;
        if (ctrl && !shift) {
            result = drag_base_;
            QSet<QString> run = curves_in_rows(qMin(drag_anchor_row_, row), qMax(drag_anchor_row_, row));
            for (const QString& c : run) {
                if (result.contains(c)) result.remove(c);
                else result.insert(c);
            }
        } else if (shift) {
            int a = anchor_row();
            if (a < 0) a = drag_anchor_row_;
            QSet<QString> run = curves_in_rows(qMin(a, row), qMax(a, row));
            if (shift_adds_range_) {
                result = shift_range_base_;
                result.unite(run);
            } else if (ctrl) {
                result = drag_base_;
                result.unite(run);
            } else {
                result = run;
            }
        } else {
            result = curves_in_rows(qMin(drag_anchor_row_, row), qMax(drag_anchor_row_, row));
        }
        if (result != selected_) {
            selected_ = result;
            update();
            emit selectionChanged();
        }
    }
    void mouseMoveEvent(QMouseEvent* e) override {
        if (drag_anchor_row_ >= 0 && (e->buttons() & Qt::LeftButton) && !rows_.isEmpty()) {
            int y = int(e->position().y());
            bool scrolled = false;
            if (y < 0 && vbar_->isVisible() && vbar_->value() > 0) {
                vbar_->setValue(qMax(0, vbar_->value() - kRowH));
                scrolled = true;
            } else if (y >= height() && vbar_->isVisible() && vbar_->value() < vbar_->maximum()) {
                vbar_->setValue(qMin(vbar_->maximum(), vbar_->value() + kRowH));
                scrolled = true;
            }
            int row = y < 0 ? 0 : (y >= height() ? rows_.size() - 1 : row_at(y));
            if (row < 0) row = 0;
            if (row != drag_anchor_row_ || drag_active_ || scrolled) {
                drag_active_ = true;
                hover_row_ = row;
                apply_drag_selection(row, e->modifiers());
                update();
            }
            return;
        }
        int r = row_at(int(e->position().y()));
        if (r != hover_row_) {
            hover_row_ = r;
            update();
        }
    }
    void mouseReleaseEvent(QMouseEvent* e) override {
        if (e->button() != Qt::LeftButton) { QWidget::mouseReleaseEvent(e); return; }
        drag_anchor_row_ = -1;
        drag_active_ = false;
        drag_base_.clear();
    }
    void leaveEvent(QEvent*) override {
        if (hover_row_ >= 0) {
            hover_row_ = -1;
            update();
        }
    }
    void mousePressEvent(QMouseEvent* e) override {
        if (e->button() != Qt::LeftButton) return;
        int r = row_at(int(e->position().y()));
        if (r < 0) {
            drag_anchor_row_ = -1;
            drag_active_ = false;
            bool hadSelection = !selected_.isEmpty();
            selected_.clear();
            selection_anchor_.clear();
            shift_adds_range_ = false;
            shift_range_base_.clear();
            update();
            emit emptyClicked();
            if (hadSelection) emit selectionChanged();
            return;
        }
        int oi = -1, ci = -1;
        Part part = part_at(r, e->position().toPoint(), oi, ci);
        if (oi < 0) return;
        GraphObject& o = objects_[oi];
        drag_anchor_row_ = -1;
        drag_active_ = false;
        if (part == CollapseAttrs) {
            if (collapsedAttrs_.contains(o.path)) collapsedAttrs_.remove(o.path);
            else collapsedAttrs_.insert(o.path);
            rebuild_rows();
            update();
            return;
        }
        if (part == Children) {
            if (expandedChildren_.contains(o.path)) expandedChildren_.remove(o.path);
            else expandedChildren_.insert(o.path);
            rebuild_rows();
            update();
            return;
        }
        if (part == HeaderLock) {
            bool any = false;
            QStringList plugs;
            for (const GraphChannel& c : o.channels) {
                any |= c.locked;
                if (!c.plug.isEmpty()) plugs << c.plug;
            }
            // Copy the plugs before emitting: a slot may refresh the scene and rebuild objects_.
            for (const QString& plug : plugs) emit lockToggled(plug, !any);
            return;
        }
        if (part == HeaderMute) {
            bool any = false;
            QStringList plugs;
            for (const GraphChannel& c : o.channels) {
                any |= c.muted;
                if (!c.plug.isEmpty()) plugs << c.plug;
            }
            for (const QString& plug : plugs) emit muteToggled(plug, !any);
            return;
        }
        if (part == Pin) {
            if (!show_pins_) return;
            const QString curve = o.channels[ci].curve;
            emit pinToggled(curve, !pinned_.contains(curve));
            return;
        }
        if (part == Lock) {
            const QString plug = o.channels[ci].plug;
            const bool locked = o.channels[ci].locked;
            if (!plug.isEmpty()) emit lockToggled(plug, !locked);
            return;
        }
        if (part == Mute) {
            const QString plug = o.channels[ci].plug;
            const bool muted = o.channels[ci].muted;
            if (!plug.isEmpty()) emit muteToggled(plug, !muted);
            return;
        }
        const Row& row = rows_[r];
        drag_base_ = selected_;
        drag_anchor_row_ = r;
        drag_active_ = false;
        if (row.kind == Row::Object || row.kind == Row::Channel)
            select_row_click(r, e->modifiers());
    }
    void contextMenuEvent(QContextMenuEvent* e) override {
        int r = row_at(e->y());
        QString path;
        if (r >= 0 && r < rows_.size()) path = objects_[rows_[r].oi].path;
        emit contextRequested(e->globalPos(), path);
        e->accept();
    }
    bool event(QEvent* ev) override {
        if (ev->type() == QEvent::ToolTip) {
            auto* he = static_cast<QHelpEvent*>(ev);
            int r = row_at(he->y());
            if (r >= 0 && r < rows_.size()) {
                const Row& row = rows_[r];
                const GraphObject& o = objects_[row.oi];
                int oi = -1, ci = -1;
                Part part = part_at(r, he->pos(), oi, ci);
                QString tip;
                if (part == CollapseAttrs) tip = "Show or hide the object's animated attributes";
                else if (part == Children) tip = "Show or hide the object's shape nodes";
                else if (part == Pin) tip = pinned_.contains(o.channels[ci].curve) ? "Unpin Channel" : "Pin Channel";
                else if (part == Lock) tip = o.channels[ci].locked ? "Unlock the channel for editing" : "Lock the channel from editing";
                else if (part == Mute) tip = o.channels[ci].muted ? "Unmute the channel" : "Mute the channel";
                else if (part == HeaderLock) tip = "Lock the channel from editing";
                else if (part == HeaderMute) tip = "Mute the channel";
                else if (row.kind == Row::Channel) tip = o.channels[row.ci].label + "\nType: " + type_phrase(o.type);
                else if (row.kind == Row::Child) tip = shape_name(row.path) + "\nType: " + type_phrase(QString("mesh"));
                else if (row.kind == Row::Object) tip = o.name + "\nType: " + type_phrase(o.type);
                if (!tip.isEmpty()) {
                    QToolTip::showText(he->globalPos(), tip, this);
                    return true;
                }
            }
            QToolTip::hideText();
            return true;
        }
        return QWidget::event(ev);
    }
private:
    QVector<GraphObject> objects_;
    QVector<Row> rows_;
    QSet<QString> selected_, pinned_, collapsedAttrs_, expandedChildren_;
    int shape_mode_ = 0;
    QSet<QString> object_filters_, attr_filters_;
    bool invert_ = false, show_shapes_ = true, show_pins_ = true;
    int theme_ = 0;
    QString search_;
    QScrollBar* vbar_ = nullptr;
    int scroll_ = 0, hover_row_ = -1;
    int drag_anchor_row_ = -1;
    bool drag_active_ = false;
    QSet<QString> drag_base_;
    QString selection_anchor_;
    bool shift_adds_range_ = false;
    QSet<QString> shift_range_base_;
    QSet<QString> key_curves_;
};

class ChannelPanel : public QWidget {
    Q_OBJECT
public:
    explicit ChannelPanel(QWidget* parent = nullptr) : QWidget(parent) {
        setObjectName("graphChannelPanel");
        setMinimumWidth(0);
        auto* v = new QVBoxLayout(this);
        v->setContentsMargins(0, 0, 0, 0);
        v->setSpacing(0);
        auto* top = new QWidget(this);
        top->setObjectName("graphChannelTop");
        auto* tl = new QVBoxLayout(top);
        tl->setContentsMargins(4, 7, 4, 4);
        auto* row = new QHBoxLayout();
        row->setContentsMargins(0, 0, 0, 0);
        bar_ = new SearchBar(top);
        row->addWidget(bar_);
        tl->addLayout(row);
        v->addWidget(top);
        list_ = new ChannelList(this);
        v->addWidget(list_, 1);
        connect(bar_, &SearchBar::searchChanged, this, [this](const QString& t) { list_->set_search(t); emit searchChanged(t); });
        connect(bar_, &SearchBar::committed, this, [this](const QString& t) { emit searchCommitted(t); });
        connect(list_, &ChannelList::selectionChanged, this, &ChannelPanel::selectionChanged);
        connect(list_, &ChannelList::emptyClicked, this, &ChannelPanel::emptyClicked);
        connect(list_, &ChannelList::lockToggled, this, &ChannelPanel::lockToggled);
        connect(list_, &ChannelList::muteToggled, this, &ChannelPanel::muteToggled);
        connect(list_, &ChannelList::pinToggled, this, &ChannelPanel::pinToggled);
        connect(list_, &ChannelList::contextRequested, this, &ChannelPanel::contextRequested);
    }
    void set_objects(const QVector<GraphObject>& objs) {
        // ChannelList keeps the current search across object refreshes, so one rebuild serves both.
        list_->set_objects(objs);
    }
    void set_selected(const QSet<QString>& curves) { list_->set_selected(curves); }
    QSet<QString> selected_curves() const { return list_->selected_curves(); }
    QStringList object_paths() const { return list_->object_paths(); }
    QStringList selected_object_paths() const { return list_->selected_object_paths(); }
    void set_pinned(const QSet<QString>& pins) { list_->set_pinned(pins); }
    void set_show_pins(bool on) { list_->set_show_pins(on); }
    void set_selected_key_curves(const QSet<QString>& curves) { list_->set_selected_key_curves(curves); }
    void set_show_shapes(bool on) { list_->set_show_shapes(on); }
    void set_show_animated_shapes(int mode) { list_->set_show_animated_shapes(mode); }
    void set_theme(int theme) { list_->set_theme(theme); }
    void set_object_filters(const QSet<QString>& kinds, bool invert) { list_->set_object_filters(kinds, invert); }
    void set_attr_filters(const QSet<QString>& attrs, bool invert) { list_->set_attr_filters(attrs, invert); }
    void set_search(const QString& text) { bar_->edit()->setText(text); }
    void focus_search() { bar_->focus_search(); }
    void collapse_all_attributes() { list_->collapse_all_attributes(); }
    void expand_all_attributes() { list_->expand_all_attributes(); }
    void expand_children_of(const QString& path) { list_->expand_children_of(path); }
    void collapse_children_of(const QString& path) { list_->collapse_children_of(path); }
    void select_curves(const QSet<QString>& curves) { list_->select_curves(curves); }
    void clear_selection() { list_->clear_selection(); }
signals:
    void selectionChanged();
    void emptyClicked();
    void lockToggled(const QString& plug, bool locked);
    void muteToggled(const QString& plug, bool muted);
    void pinToggled(const QString& curve, bool pinned);
    void searchChanged(const QString& text);
    void searchCommitted(const QString& text);
    void contextRequested(const QPoint& globalPos, const QString& objectPath);
private:
    SearchBar* bar_ = nullptr;
    ChannelList* list_ = nullptr;
};

// ---------------------------------------------------------------------------------------------------------------------
// Outliner / graph splitter: a minimum expanded width, a visible grip handle, and snapping closed when dragged narrower.

static constexpr int kOutlinerMinWidth = 240;
static constexpr int kOutlinerHandleWidth = 10;
static constexpr int kCanvasMinWidth = 200;

class GraphSplitContainer;

class GraphHandle : public QWidget {
public:
    explicit GraphHandle(GraphSplitContainer* owner);
protected:
    void paintEvent(QPaintEvent*) override;
    void mousePressEvent(QMouseEvent* e) override;
    void mouseMoveEvent(QMouseEvent* e) override;
    void mouseReleaseEvent(QMouseEvent* e) override;
    void enterEvent(QEnterEvent*) override;
    void leaveEvent(QEvent*) override;
private:
    GraphSplitContainer* owner_ = nullptr;
    QPoint press_global_;
    int start_width_ = 0;
    bool was_collapsed_ = false;
    bool dragging_ = false;
    bool hover_ = false;
};

class GraphSplitContainer : public QWidget {
public:
    explicit GraphSplitContainer(QWidget* parent = nullptr) : QWidget(parent) {
        setObjectName("graphSplitContainer");
        setMinimumSize(120, 80);
        handle_ = new GraphHandle(this);
    }
    void setChildren(ChannelPanel* panel, CurveCanvas* canvas) {
        panel_ = panel;
        canvas_ = canvas;
        panel_->setParent(this);
        canvas_->setParent(this);
        collapsed_ = false;
        panel_width_ = kOutlinerMinWidth;
        expanded_width_ = kOutlinerMinWidth;
        panel_->show();
        handle_->raise();
        layoutChildren();
    }
    bool isCollapsed() const { return collapsed_; }
    int panelWidth() const { return collapsed_ ? 0 : panel_width_; }
    int expandedWidth() const { return qMax(expanded_width_, kOutlinerMinWidth); }
    void setPanelWidth(int w) {
        if (!panel_) return;
        if (w < kOutlinerMinWidth) { collapse(); return; }
        int maxW = maxPanelWidth();
        if (maxW < kOutlinerMinWidth) { collapse(); return; }
        if (collapsed_) {
            auto_collapsed_ = false;
            collapsed_ = false;
            panel_->show();
        }
        panel_width_ = qBound(kOutlinerMinWidth, w, maxW);
        expanded_width_ = qMax(expanded_width_, panel_width_);
        layoutChildren();
    }
    void collapse() {
        if (!panel_ || collapsed_) return;
        auto_collapsed_ = false;
        expanded_width_ = qMax(expanded_width_, panel_width_);
        collapsed_ = true;
        panel_width_ = 0;
        panel_->hide();
        layoutChildren();
    }
    void expand() {
        if (!panel_) return;
        auto_collapsed_ = false;
        int maxW = maxPanelWidth();
        if (maxW < kOutlinerMinWidth) { collapse(); return; }
        collapsed_ = false;
        panel_->show();
        panel_width_ = qBound(kOutlinerMinWidth, expandedWidth(), maxW);
        expanded_width_ = qMax(expanded_width_, panel_width_);
        layoutChildren();
    }
    void togglePanel() {
        if (collapsed_) expand();
        else collapse();
    }
protected:
    void resizeEvent(QResizeEvent*) override { layoutChildren(); }
private:
    int maxPanelWidth() const { return qMax(0, width() - kOutlinerHandleWidth - kCanvasMinWidth); }
    void layoutChildren() {
        if (!handle_ || !canvas_) return;
        const int W = width(), H = height(), hw = kOutlinerHandleWidth;
        const bool hasRoom = maxPanelWidth() >= kOutlinerMinWidth;
        if (auto_collapsed_ && hasRoom && panel_) {
            auto_collapsed_ = false;
            collapsed_ = false;
            panel_->show();
            panel_width_ = qBound(kOutlinerMinWidth, expanded_width_, maxPanelWidth());
        }
        if (!panel_ || collapsed_ || !hasRoom) {
            if (panel_ && !collapsed_) {
                expanded_width_ = qMax(expanded_width_, panel_width_);
                collapsed_ = true;
                auto_collapsed_ = !hasRoom;
                panel_width_ = 0;
            }
            if (panel_) panel_->hide();
            handle_->setGeometry(0, 0, hw, H);
            canvas_->setGeometry(hw, 0, qMax(0, W - hw), H);
            handle_->raise();
            return;
        }
        int maxW = maxPanelWidth();
        panel_width_ = qBound(kOutlinerMinWidth, panel_width_, maxW);
        expanded_width_ = qMax(expanded_width_, panel_width_);
        panel_->setGeometry(0, 0, panel_width_, H);
        handle_->setGeometry(panel_width_, 0, hw, H);
        canvas_->setGeometry(panel_width_ + hw, 0, qMax(0, W - panel_width_ - hw), H);
        handle_->raise();
    }
    ChannelPanel* panel_ = nullptr;
    CurveCanvas* canvas_ = nullptr;
    GraphHandle* handle_ = nullptr;
    bool collapsed_ = false;
    bool auto_collapsed_ = false;
    int panel_width_ = kOutlinerMinWidth;
    int expanded_width_ = kOutlinerMinWidth;
};

GraphHandle::GraphHandle(GraphSplitContainer* owner) : QWidget(owner), owner_(owner) {
    setObjectName("graphSplitHandle");
    setCursor(Qt::SplitHCursor);
    setMouseTracking(true);
    setToolTip("Drag to resize the outliner; click to collapse or expand");
}

void GraphHandle::mousePressEvent(QMouseEvent* e) {
        if (e->button() != Qt::LeftButton) { QWidget::mousePressEvent(e); return; }
        press_global_ = e->globalPosition().toPoint();
        start_width_ = owner_->panelWidth();
        was_collapsed_ = owner_->isCollapsed();
        dragging_ = false;
        e->accept();
    }
void GraphHandle::mouseMoveEvent(QMouseEvent* e) {
        if (!(e->buttons() & Qt::LeftButton)) return;
        int dx = e->globalPosition().toPoint().x() - press_global_.x();
        if (!dragging_ && std::abs(dx) > 3) dragging_ = true;
        if (!dragging_) return;
        if (was_collapsed_) {
            if (dx > 4) owner_->setPanelWidth(kOutlinerMinWidth + (dx - 4));
            else owner_->collapse();
        } else {
            int target = start_width_ + dx;
            if (target < kOutlinerMinWidth) owner_->collapse();
            else owner_->setPanelWidth(target);
        }
        update();
    }
void GraphHandle::mouseReleaseEvent(QMouseEvent* e) {
        if (e->button() != Qt::LeftButton) { QWidget::mouseReleaseEvent(e); return; }
        int dx = e->globalPosition().toPoint().x() - press_global_.x();
        if (!dragging_) owner_->togglePanel();
        else if (was_collapsed_ && dx <= 4) owner_->collapse();
        dragging_ = false;
        update();
    }
void GraphHandle::enterEvent(QEnterEvent*) { hover_ = true; update(); }
void GraphHandle::leaveEvent(QEvent*) { hover_ = false; update(); }

void GraphHandle::paintEvent(QPaintEvent*) {
    QPainter p(this);
    p.setRenderHint(QPainter::Antialiasing, true);
    const bool classic = classic_theme();
    const QColor hi = classic ? QColor(82, 133, 166) : theme_color("hi");
    if (owner_->isCollapsed()) {
        p.fillRect(rect(), classic ? (hover_ ? QColor(67, 92, 108) : QColor(53, 72, 84))
                                   : (hover_ ? theme_color("hover") : theme_color("chrome")));
        p.setPen(QPen(hi, 2));
        p.drawLine(QPointF(1, 0), QPointF(1, height()));
        p.setPen(QPen(classic ? QColor(30, 38, 44) : theme_color("border"), 1));
        p.drawLine(QPointF(width() - 1, 0), QPointF(width() - 1, height()));
        // A right-pointing hint that the outliner can be dragged back out.
        p.setPen(Qt::NoPen);
        p.setBrush(classic ? (hover_ ? QColor(230, 236, 242) : QColor(198, 208, 216))
                           : palette().color(QPalette::WindowText));
        const double cy = height() / 2.0, cx = width() / 2.0 + 1.0;
        p.drawPolygon(QPolygonF({QPointF(cx - 2.5, cy - 5), QPointF(cx + 2.5, cy), QPointF(cx - 2.5, cy + 5)}));
        return;
    }
    p.fillRect(rect(), classic ? (hover_ ? QColor(55, 65, 73) : QColor(41, 41, 41))
                               : (hover_ ? theme_color("hover") : theme_color("chrome")));
    p.setPen(QPen(classic ? QColor(28, 28, 28) : theme_color("border"), 1));
    p.drawLine(QPointF(0, 0), QPointF(0, height()));
    p.drawLine(QPointF(width() - 1, 0), QPointF(width() - 1, height()));
    // Visible grip along the separator, centered vertically so it is easy to find and drag.
    p.setPen(QPen(classic ? (hover_ ? QColor(220, 226, 232) : QColor(132, 138, 144))
                          : (hover_ ? palette().color(QPalette::WindowText) : theme_color("dim")), 1.2, Qt::SolidLine, Qt::RoundCap));
    const double cx = width() / 2.0, cy = height() / 2.0;
    for (int i = -3; i <= 3; ++i) p.drawLine(QPointF(cx - 2.5, cy + i * 4.0), QPointF(cx + 2.5, cy + i * 4.0));
}

// ---------------------------------------------------------------------------------------------------------------------
// The Graph Editor window

GraphEditor::GraphEditor(QWidget* parent) : QWidget(parent) {
    setWindowTitle("Graph Editor");
    auto* v = new QVBoxLayout(this);
    v->setContentsMargins(0, 0, 0, 0);
    v->setSpacing(0);
    split_ = new GraphSplitContainer(this);
    panel_ = new ChannelPanel(split_);
    canvas_ = new CurveCanvas(split_);
    split_->setChildren(panel_, canvas_);
    build_menus(v);
    build_toolbar(v);
    v->addWidget(split_, 1);

    connect(panel_, &ChannelPanel::selectionChanged, this, [this] {
        update_visibility();
        QSet<QString> keyCurves;
        for (auto& k : canvas_->selected_keys()) keyCurves.insert(k.first);
        panel_->set_selected_key_curves(keyCurves);
        if (auto_frame_) canvas_->frame(false);
        else if (auto_frame_time_) canvas_->frame_time(false);
        update_stats();
        update_toolbar_state();
    });
    connect(panel_, &ChannelPanel::emptyClicked, this, [this] {
        if (canvas_) canvas_->clear_selection();
    });
    connect(panel_, &ChannelPanel::lockToggled, this, [this](const QString& plug, bool locked) {
        if (plug.isEmpty()) return;
        suppress_scene_refresh_ = true;
        exec("setAttr", QJsonObject{{"args", QJsonArray{plug}}, {"lock", locked}});
        suppress_scene_refresh_ = false;
        refresh();
    });
    connect(panel_, &ChannelPanel::muteToggled, this, [this](const QString& plug, bool muted) {
        if (plug.isEmpty()) return;
        QJsonObject call{{"args", QJsonArray{plug}}};
        if (!muted) call["disable"] = true;
        suppress_scene_refresh_ = true;
        exec("muteChannel", call);
        suppress_scene_refresh_ = false;
        refresh();
    });
    connect(panel_, &ChannelPanel::pinToggled, this, [this](const QString& curve, bool pinned) {
        if (pinned) pinned_.insert(curve);
        else pinned_.remove(curve);
        panel_->set_pinned(pinned_);
        update_visibility();
        update_stats();
        update_toolbar_state();
    });
    connect(panel_, &ChannelPanel::contextRequested, this, [this](const QPoint& gp, const QString&) {
        GraphMenu menu(this);
        QAction* dagOnly = menu.addAction("Show DAG Objects Only");
        dagOnly->setCheckable(true);
        dagOnly->setEnabled(false);
        dagOnly->setToolTip("Not implemented yet");
        check_action(&menu, "Shapes", show_shapes_, [this](bool on) {
            show_shapes_ = on;
            panel_->set_show_shapes(on);
        });
        menu.addSeparator();
        plain_action(&menu, "Collapse All Attributes", [this] { panel_->collapse_all_attributes(); });
        plain_action(&menu, "Expand All Attributes", [this] { panel_->expand_all_attributes(); });
        menu.addSeparator();
        unavailable(&menu, "Reveal Selected");
        const QStringList unavailableMenus{"Hide In Outliner", "Reference", "Scene Assembly", "Asset", "Display", "Show"};
        for (const QString& label : unavailableMenus) {
            QAction* a = menu.addAction(label);
            a->setEnabled(false);
            a->setToolTip("Not implemented yet");
        }
        menu.addSeparator();
        QMenu* layerFilter = menu.addMenu("Animation Layers Filter");
        check_action(layerFilter, "Show Layer Weight", show_layer_weight_, [this](bool on) {
            show_layer_weight_ = on;
            refresh();
        }, "Show the selected animation layers' weight curves");
        menu.addSeparator();
        QAction* rs = menu.addAction("Render Setup");
        rs->setEnabled(false);
        rs->setToolTip("Not implemented yet");
        menu.exec(gp);
    });
    connect(canvas_, &CurveCanvas::keysChanged, this, [this] { refresh(); });
    connect(canvas_, &CurveCanvas::selectionChanged, this, [this] {
        if (isolate_) update_visibility();
        QSet<QString> keyCurves;
        for (auto& k : canvas_->selected_keys()) keyCurves.insert(k.first);
        if (panel_) panel_->set_selected_key_curves(keyCurves);
        update_stats();
        update_toolbar_state();
    });
    connect(canvas_, &CurveCanvas::timeDragged, this, [this](double t) {
        exec_quiet("currentTime", QJsonObject{{"args", QJsonArray{t}}});
        Host::get()->poke();
    });
    connect(Host::get(), &Host::sceneChanged, this, [this] {
        if (isVisible() && !suppress_scene_refresh_) refresh();
    });
    refresh_playback_range();
    resize(1280, 640);
}

void GraphEditor::showEvent(QShowEvent* e) {
    QWidget::showEvent(e);
    if (!splitter_initialized_) {
        splitter_initialized_ = true;
        QTimer::singleShot(0, this, [this] {
            if (split_) split_->setPanelWidth(kOutlinerMinWidth);
            if (canvas_) {
                canvas_->frame(false);
                canvas_->setFocus();
            }
        });
    }
}

void GraphEditor::refresh_playback_range() {
    double lo = ask("playbackOptions", QJsonObject{{"query", true}, {"minTime", true}}).toDouble(0);
    double hi = ask("playbackOptions", QJsonObject{{"query", true}, {"maxTime", true}}).toDouble(100);
    if (!(hi > lo)) hi = lo + 100;
    play_min_ = lo;
    play_max_ = hi;
    if (canvas_) canvas_->set_play_range(play_min_, play_max_);
}

void GraphEditor::build_toolbar(QVBoxLayout* v) {
    tool_bar_ = new QToolBar(this);
    tool_bar_->setObjectName("graphToolbar");
    tool_bar_->setIconSize(QSize(22, 22));
    tool_bar_->setToolButtonStyle(Qt::ToolButtonIconOnly);
    tool_bar_->setMovable(false);
    tool_bar_->setFloatable(false);
    tool_bar_->setFixedHeight(32);

    auto add_icon = [this](const QString& kind, const QString& tip, const QString& name, std::function<void()> fn, bool checkable = false) {
        QAction* a = tool_bar_->addAction(graph_icon(kind), "");
        a->setToolTip(tip);
        a->setStatusTip(tip);
        a->setText(name.isEmpty() ? tip : name);
        a->setCheckable(checkable);
        if (fn) connect(a, &QAction::triggered, this, [fn = std::move(fn)](bool) { fn(); });
        return a;
    };
    auto add_unavailable = [this](const QString& kind, const QString& name) {
        QAction* a = tool_bar_->addAction(graph_icon(kind), name);
        a->setEnabled(false);
        a->setToolTip("Not implemented yet");
        a->setStatusTip("Not implemented yet");
        return a;
    };
    auto add_sep = [this](bool extra) {
        QAction* s = tool_bar_->addSeparator();
        if (extra) simple_extra_actions_.append(s);
        return s;
    };

    // Key tools.
    QActionGroup* toolGroup = new QActionGroup(this);
    toolGroup->setExclusionPolicy(QActionGroup::ExclusionPolicy::ExclusiveOptional);
    auto add_tool = [&](int idx, const QString& kind, const QString& tip, const QString& tool) {
        QAction* a = add_icon(kind, tip, tip, [this, tool] {
            CurveCanvas::set_tool(tool);
            update_toolbar_state();
        }, true);
        toolGroup->addAction(a);
        tool_actions_[idx] = a;
        return a;
    };
    add_tool(0, "move_key", "Move Nearest Picked Key Tool", "move");
    add_tool(1, "insert_key", "Insert Keys Tool", "insert");
    add_unavailable("lattice", "Lattice Deform Keys");
    add_tool(2, "region", "Region Tool: Scale or move keys", "region");
    add_unavailable("retime", "Retime Tool: scale and ripple keys");
    add_sep(false);

    // Keyframe stats fields.
    stats_t_ = new QLineEdit(tool_bar_);
    stats_v_ = new QLineEdit(tool_bar_);
    stats_t_->setObjectName("graphStat");
    stats_v_->setObjectName("graphStat");
    stats_t_->setFixedSize(56, 20);
    stats_v_->setFixedSize(68, 20);
    stats_t_->setAlignment(Qt::AlignCenter);
    stats_v_->setAlignment(Qt::AlignCenter);
    stats_t_->setToolTip("Enter a value for the selected key's time");
    stats_v_->setToolTip("Enter a value for the selected key");
    tool_bar_->addWidget(stats_t_);
    tool_bar_->addWidget(stats_v_);
    auto set_stat = [this](const char* flag, QLineEdit* le) {
        bool ok = false;
        double x = le->text().toDouble(&ok);
        if (!ok) return;
        QJsonArray keys;
        const auto editable = canvas_->editable_selected_keys();
        for (auto& k : editable) keys.append(QJsonArray{k.first, k.second});
        if (keys.isEmpty()) return;
        const bool movesTime = QString(flag) == "time";
        if (movesTime) {
            QVector<QPair<QString, double>> moved;
            for (auto& k : editable) moved.append({k.first, x});
            canvas_->begin_pending_selection(moved);
        }
        exec("editKeys", QJsonObject{{"keys", keys}, {flag, x}});
        refresh();
        if (movesTime) canvas_->end_pending_selection();
    };
    connect(stats_t_, &QLineEdit::returnPressed, this, [this, set_stat] { set_stat("time", stats_t_); });
    connect(stats_v_, &QLineEdit::returnPressed, this, [this, set_stat] { set_stat("value", stats_v_); });
    add_sep(false);

    // Frame controls.
    add_icon("frame_all", "Frame all displayed keys", "Frame All", [this] { canvas_->frame(false); });
    add_icon("frame_playback", "Frame playback range", "Frame Playback Range", [this] {
        refresh_playback_range();
        canvas_->frame_playback_range(play_min_, play_max_);
    });
    add_icon("center_time", "Center at current time", "Center Current Time", [this] { canvas_->center_time(canvas_->time()); });
    add_sep(false);

    // Tangent types.
    QActionGroup* tanGroup = new QActionGroup(this);
    tanGroup->setExclusionPolicy(QActionGroup::ExclusionPolicy::ExclusiveOptional);
    struct TanDef { const char* kind; const char* tip; const char* type; bool out_only; };
    const TanDef tanDefs[] = {
        {"auto_span", "Auto tangents (Span)", "auto", false},
        {"auto_ease", "Auto tangents (Ease)", "autoease", false},
        {"auto_mix", "Auto tangents (Mix)", "automix", false},
        {"auto_custom", "Auto tangents (Custom)", "autocustom", false},
        {"spline", "Spline tangents", "spline", false},
        {"clamped", "Clamped tangents", "clamped", false},
        {"linear", "Linear tangents", "linear", false},
        {"flat", "Flat tangents", "flat", false},
        {"step", "Step tangents", "step", true},
        {"plateau", "Plateau tangents", "plateau", false},
    };
    for (const TanDef& d : tanDefs) {
        QString type = d.type, tip = d.tip;
        bool outOnly = d.out_only;
        QAction* a = add_icon(d.kind, tip, tip, [this, type, outOnly] {
            if (outOnly) set_tangents_side(true, type);
            else set_tangents(type, type);
            update_toolbar_state();
        }, true);
        tanGroup->addAction(a);
        tangent_actions_.insert(type, a);
        if (QString(d.kind) == "step") a->setData("step");
    }
    if (QAction* autoSpan = tangent_actions_.value("auto")) autoSpan->setChecked(true);
    add_sep(false);

    auto make_default_menu = [this](bool out) {
        auto* menu = new GraphMenu(this);
        auto fill = [this, menu, out] {
            menu->clear();
            QActionGroup* g = new QActionGroup(menu);
            const QStringList types{"auto", "autoease", "automix", "autocustom", "spline", "linear", "clamped", "flat", "plateau"};
            const QStringList labels{"Auto Span", "Auto Ease", "Auto Mix", "Auto Custom", "Spline", "Linear", "Clamped", "Flat", "Plateau"};
            QStringList allTypes = types, allLabels = labels;
            if (out) { allTypes << "step"; allLabels << "Stepped"; }
            QJsonObject q{{"query", true}, {"global", true}, {out ? "outTangentType" : "inTangentType", true}};
            QString cur = ask("keyTangent", q).toString();
            for (int i = 0; i < allTypes.size(); ++i) {
                QAction* a = menu->addAction(allLabels.at(i));
                a->setCheckable(true);
                a->setChecked(allTypes.at(i) == cur);
                g->addAction(a);
                QString type = allTypes.at(i);
                connect(a, &QAction::triggered, this, [out, type] {
                    QJsonObject call{{"global", true}};
                    call[out ? "outTangentType" : "inTangentType"] = type;
                    exec("keyTangent", call);
                });
            }
        };
        connect(menu, &QMenu::aboutToShow, this, fill);
        fill();
        return menu;
    };
    QAction* defIn = tool_bar_->addAction(graph_icon("default_in"), "Set the default in tangent type");
    defIn->setToolTip("Set the default in tangent type");
    defIn->setStatusTip("Set the default in tangent type");
    QAction* defOut = tool_bar_->addAction(graph_icon("default_out"), "Set the default out tangent type");
    defOut->setToolTip("Set the default out tangent type");
    defOut->setStatusTip("Set the default out tangent type");
    if (auto* b = qobject_cast<QToolButton*>(tool_bar_->widgetForAction(defIn))) {
        b->setPopupMode(QToolButton::InstantPopup);
        b->setMenu(make_default_menu(false));
    }
    if (auto* b = qobject_cast<QToolButton*>(tool_bar_->widgetForAction(defOut))) {
        b->setPopupMode(QToolButton::InstantPopup);
        b->setMenu(make_default_menu(true));
    }
    add_sep(true);

    // Buffer curve.
    QAction* snap = add_icon("buffer_snapshot", "Buffer curve snapshot: Select a curve to buffer", "Buffer Curve Snapshot", [this] {
        QJsonArray cs = target_curves();
        if (cs.isEmpty()) return;
        exec("bufferCurve", QJsonObject{{"args", cs}, {"overwrite", true}});
        refresh();
    });
    QAction* swap = add_icon("buffer_swap", "Swap buffer curve", "Swap Buffer Curve", [this] {
        QJsonArray cs = target_curves();
        if (cs.isEmpty()) return;
        exec("bufferCurve", QJsonObject{{"args", cs}, {"swap", true}});
        refresh();
    });
    simple_extra_actions_ << snap << swap;
    add_sep(true);

    // Tangent actions on the selected keys.
    auto key_toolbar_cmd = [this](const QString& name, QJsonObject call) {
        QJsonArray cs = target_curves();
        if (cs.isEmpty() || !sync_selection()) return;
        call["args"] = cs;
        call["selected"] = true;
        exec(name, call);
        refresh();
    };
    break_action_ = add_icon("break_tangents", "Break tangents", "Break Tangents", [key_toolbar_cmd] {
        key_toolbar_cmd("keyTangent", QJsonObject{{"edit", true}, {"lock", false}});
    }, true);
    unify_action_ = add_icon("unify_tangents", "Unify tangents", "Unify Tangents", [key_toolbar_cmd] {
        key_toolbar_cmd("keyTangent", QJsonObject{{"edit", true}, {"unify", true}});
    }, true);
    free_action_ = add_icon("free_length", "Free tangent length", "Free Tangent Length", [key_toolbar_cmd] {
        key_toolbar_cmd("keyTangent", QJsonObject{{"edit", true}, {"weightLock", false}});
    }, true);
    lock_action_ = add_icon("lock_length", "Lock tangent length", "Lock Tangent Length", [key_toolbar_cmd] {
        key_toolbar_cmd("keyTangent", QJsonObject{{"edit", true}, {"weightLock", true}});
    }, true);
    simple_extra_actions_ << break_action_ << unify_action_ << free_action_ << lock_action_;
    add_sep(true);

    auto_load_action_ = add_icon("autoload", "Auto load Graph Editor on/off", "Auto load Graph Editor", [this] {
        auto_load_ = auto_load_action_->isChecked();
        if (auto_load_menu_action_) { QSignalBlocker b(auto_load_menu_action_); auto_load_menu_action_->setChecked(auto_load_); }
        if (load_selected_action_) load_selected_action_->setEnabled(!auto_load_);
        if (add_selected_action_) add_selected_action_->setEnabled(!auto_load_);
        bookmark_override_ = false;
        override_nodes_.clear();
        if (auto_load_) refresh();
        else loaded_nodes_ = panel_->object_paths();
    }, true);
    auto_load_action_->setChecked(true);
    add_sep(false);

    // Drag constraint cycle.
    drag_constraint_action_ = add_icon("drag_unconstrained", "Unconstrained drag", "Unconstrained drag", [this] {
        drag_mode_ = (drag_mode_ + 1) % 3;
        canvas_->set_drag_constraint(drag_mode_);
        const QString tips[3]{"Unconstrained drag", "Constrained x-axis drag", "Constrained y-axis drag"};
        const QString kinds[3]{"drag_unconstrained", "drag_x", "drag_y"};
        drag_constraint_action_->setIcon(graph_icon(kinds[drag_mode_]));
        drag_constraint_action_->setToolTip(tips[drag_mode_]);
        drag_constraint_action_->setStatusTip(tips[drag_mode_]);
    });
    time_snap_action_ = add_icon("time_snap", "Time snap on/off", "Time snap", [this] {
        canvas_->set_time_snap(time_snap_action_->isChecked());
    }, true);
    time_snap_action_->setChecked(true);
    value_snap_action_ = add_icon("value_snap", "Value snap on/off", "Value snap", [this] {
        canvas_->set_value_snap(value_snap_action_->isChecked());
    }, true);
    value_snap_action_->setChecked(false);
    add_sep(false);

    QActionGroup* viewGroup = new QActionGroup(this);
    viewGroup->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
    const QString viewKinds[3]{"view_absolute", "view_stacked", "view_normalized"};
    const QString viewTips[3]{"Display curve in absolute view", "Display curve in stacked view", "Display curve in normalized view"};
    for (int i = 0; i < 3; ++i) {
        QAction* a = add_icon(viewKinds[i], viewTips[i], viewTips[i], [this, i] { set_view_mode(CurveDisplay(i)); }, true);
        viewGroup->addAction(a);
        display_actions_[i] = a;
        if (i == 0) a->setChecked(true);
    }
    add_sep(false);

    add_icon("pre_cycle", "Pre-infinity cycle: Select curve to cycle before its first key.", "Pre Infinity Cycle", [this] { set_infinity_targets("pre", "cycle"); });
    add_icon("pre_cycle_offset", "Pre-infinity cycle with offset: Select curve to cycle with offset before its first key.", "Pre Infinity Cycle with Offset", [this] { set_infinity_targets("pre", "cycleRelative"); });
    add_icon("post_cycle", "Post-infinity cycle: Select curve to cycle after its last key.", "Post Infinity Cycle", [this] { set_infinity_targets("post", "cycle"); });
    add_icon("post_cycle_offset", "Post-infinity cycle with offset: Select curve to cycle with offset after its first key.", "Post Infinity Cycle with Offset", [this] { set_infinity_targets("post", "cycleRelative"); });

    v->addWidget(tool_bar_);
}

void GraphEditor::build_menus(QVBoxLayout* v) {
    auto* menus = new QMenuBar(this);
    menus->setObjectName("graphMenuBar");
    v->addWidget(menus);

    auto menu = [this, menus](const QString& title) {
        auto* m = new GraphMenu(title, this);
        menus->addMenu(m);
        return m;
    };
    auto add_tip = [](QAction* a, const QString& tip) {
        if (!tip.isEmpty()) { a->setToolTip(tip); a->setStatusTip(tip); }
        return a;
    };
    auto on_curve_cmd = [this](const QString& name, QJsonObject call) {
        QJsonArray curves = target_curves();
        if (curves.isEmpty()) return;
        call["args"] = curves;
        exec(name, call);
        refresh();
    };
    auto on_key_cmd = [this](const QString& name, QJsonObject call) {
        QJsonArray cs = target_curves();
        if (cs.isEmpty() || !sync_selection()) return;
        call["args"] = cs;
        call["selected"] = true;
        exec(name, call);
        refresh();
    };
    auto breakdown = [this](bool bd) {
        if (!sync_selection()) return;
        QJsonObject call{{"args", target_curves()}, {"edit", true}, {"breakdown", bd}, {"animation", "keys"}};
        exec("keyframe", call);
        refresh();
    };

    // ---------------- Edit ----------------
    QMenu* edit = menu("Edit");
    QAction* undo = add_tip(plain_action(edit, "Undo", [this] { aztek_undo(); Host::get()->poke(); refresh(); }), "Undo the last action");
    undo->setShortcut(QKeySequence("Ctrl+Z"));
    QAction* redo = add_tip(plain_action(edit, "Redo", [this] { aztek_redo(); Host::get()->poke(); refresh(); }), "Redo the last undone action");
    redo->setShortcut(QKeySequence("Ctrl+Y"));
    connect(edit, &QMenu::aboutToShow, this, [undo, redo] {
        QJsonObject s = state();
        undo->setEnabled(s["canUndo"].toBool());
        redo->setEnabled(s["canRedo"].toBool());
    });
    edit->addSeparator();
    QAction* mark_cut = opt_action(edit, "Cut", [this] {
        if (!sync_selection()) return;
        QJsonObject call{{"args", target_curves()}, {"animation", "keys"}};
        exec("cutKey", call);
        refresh();
    });
    QAction* mark_copy = opt_action(edit, "Copy", [this] {
        if (!sync_selection()) return;
        exec("copyKey", QJsonObject{{"args", target_curves()}, {"selected", true}});
    });
    QAction* mark_paste = opt_action(edit, "Paste", [this] {
        QJsonArray plugs;
        QSet<QString> names = target_curve_set();
        for (const CurveView& c : canvas_->curves()) {
            if (!names.contains(c.curve) && !c.visible) continue;
            if (!names.isEmpty() && !names.contains(c.curve)) continue;
            if (c.clipCurve) plugs.append(c.curve);
            else if (!c.plug.isEmpty()) plugs.append(c.plug);
        }
        if (plugs.isEmpty()) {
            for (const CurveView& c : canvas_->curves()) {
                if (!c.visible) continue;
                if (c.clipCurve) plugs.append(c.curve);
                else if (!c.plug.isEmpty()) plugs.append(c.plug);
            }
        }
        if (plugs.isEmpty()) return;
        exec("pasteKey", QJsonObject{{"args", plugs}, {"option", "merge"}});
        refresh();
    });
    QAction* mark_delete = opt_action(edit, "Delete", [this] {
        if (!sync_selection()) return;
        exec("cutKey", QJsonObject{{"args", target_curves()}, {"animation", "keys"}, {"clear", true}});
        refresh();
    });
    opt_action(edit, "Scale", [this] {
        auto keys = canvas_->selected_times();
        if (keys.isEmpty()) return;
        bool ok = false;
        double factor = QInputDialog::getDouble(this, "Scale Keys", "Time scale factor:", 1.0, 0.01, 1000.0, 3, &ok);
        if (!ok) return;
        double pivot = keys[0].second;
        for (auto& k : keys) pivot = qMin(pivot, k.second);
        QJsonArray cs = target_curves();
        if (cs.isEmpty() || !sync_selection()) return;
        QVector<QPair<QString, double>> moved;
        for (auto& k : keys) moved.append({k.first, pivot + (k.second - pivot) * factor});
        canvas_->begin_pending_selection(moved);
        exec("scaleKey", QJsonObject{{"args", cs}, {"selected", true}, {"timeScale", factor}, {"timePivot", pivot}});
        refresh();
        canvas_->end_pending_selection();
    });
    QMenu* transform = sub_menu(edit, "Transformation Tools");
    QAction* moveTool = opt_action(transform, "Move Keys Tool", [this] { CurveCanvas::set_tool("move"); update_toolbar_state(); });
    moveTool->setIcon(graph_icon("move_key"));
    unavailable(transform, "Scale Keys Tool", true);
    unavailable(transform, "Lattice Deform Keys Tool", true);
    plain_action(transform, "Region Keys Tool", [this] { CurveCanvas::set_tool("region"); update_toolbar_state(); });
    unavailable(transform, "Retime Tool", true);
    transform->addSeparator();
    QMenu* sculpt = sub_menu(transform, "Sculpting Tools");
    for (const char* tool : {"Grab Tool", "Smooth Tool", "Smear Tool", "Key Reducer Tool"}) unavailable(sculpt, tool, true);
    edit->addSeparator();
    opt_action(edit, "Snap", [this] {
        auto keys = canvas_->selected_times();
        if (keys.isEmpty() || !sync_selection()) return;
        QVector<QPair<QString, double>> moved;
        for (auto& k : keys) moved.append({k.first, std::round(k.second)});
        canvas_->begin_pending_selection(moved);
        exec("snapKey", QJsonObject{{"args", target_curves()}, {"selected", true}, {"timeMultiple", 1.0}});
        refresh();
        canvas_->end_pending_selection();
    });
    plain_action(edit, "Select Unsnapped", [this] { canvas_->select_unsnapped(); });
    edit->addSeparator();
    plain_action(edit, "Select Curve Nodes", [this] {
        QJsonArray curves = target_curves();
        if (!curves.isEmpty()) exec("select", QJsonObject{{"args", curves}});
    });
    opt_action(edit, "Change Curve Color", [this] {
        QSet<QString> names = target_curve_set();
        if (names.isEmpty()) return;
        QJsonArray rgb;
        QColor c = pick_color(Qt::white, this, "Change Curve Color", false, &rgb);
        if (!c.isValid()) return;
        QStringList nodes;
        for (const CurveView& cv : canvas_->curves())
            if (names.contains(cv.curve)) nodes << cv.curve.section('|', -1);
        suppress_scene_refresh_ = true;
        for (const QString& n : nodes)
            exec("curveRGBColor", QJsonObject{{"args", QJsonArray{n, rgb.at(0), rgb.at(1), rgb.at(2)}}});
        suppress_scene_refresh_ = false;
        refresh();
    });
    plain_action(edit, "Remove Curve Color", [this] {
        QSet<QString> names = target_curve_set();
        QStringList nodes;
        for (const CurveView& cv : canvas_->curves())
            if (names.contains(cv.curve)) nodes << cv.curve.section('|', -1);
        suppress_scene_refresh_ = true;
        for (const QString& n : nodes)
            exec("curveRGBColor", QJsonObject{{"args", QJsonArray{n}}, {"remove", true}});
        suppress_scene_refresh_ = false;
        refresh();
    });
    unavailable(edit, "Set Curve Colors...");
    edit->addSeparator();
    QMenu* timewarp = sub_menu(edit, "Scene Time Warp");
    unavailable(timewarp, "Add Scene Time Warp");
    unavailable(timewarp, "Select Scene Time Warp");
    unavailable(timewarp, "Delete Scene Time Warp");
    unavailable(timewarp, "Enable Scene Time Warp");
    edit->addSeparator();
    unavailable(edit, "Preferences");

    // ---------------- View ----------------
    QMenu* view = menu("View");
    QAction* undoView = add_tip(plain_action(view, "Undo View Change", [this] { if (canvas_->undo_view(false)) {} }), "Undo the last view change");
    undoView->setShortcut(QKeySequence("Alt+Z"));
    QAction* redoView = add_tip(plain_action(view, "Redo View Change", [this] { if (canvas_->undo_view(true)) {} }), "Redo the last undone view change");
    redoView->setShortcut(QKeySequence("Alt+Y"));
    connect(view, &QMenu::aboutToShow, this, [this, undoView, redoView] {
        undoView->setEnabled(canvas_->can_undo_view());
        redoView->setEnabled(canvas_->can_redo_view());
    });
    unavailable(view, "Clip Time", false, true, true);
    view->addSeparator();
    QMenu* frameMenu = sub_menu(view, "Frame");
    QAction* frameAllAct = plain_action(frameMenu, "Frame All", [this] { canvas_->frame(false); });
    frameAllAct->setShortcut(QKeySequence("A"));
    QAction* frameSelAct = plain_action(frameMenu, "Frame Selection", [this] { canvas_->frame(true); });
    frameSelAct->setShortcut(QKeySequence("F"));
    QAction* frameRangeAct = plain_action(frameMenu, "Frame Playback Range", [this] { refresh_playback_range(); canvas_->frame_playback_range(play_min_, play_max_); });
    frameRangeAct->setShortcut(QKeySequence("G"));
    QAction* centerAct = plain_action(view, "Center Current Time", [this] { canvas_->center_time(canvas_->time()); });
    centerAct->setShortcut(QKeySequence("T"));
    view->addSeparator();
    check_action(view, "Auto Frame", auto_frame_, [this](bool on) {
        auto_frame_ = on;
        if (on) canvas_->frame(false);
    }, "As selection changes, reframe the selected curves");
    check_action(view, "Auto Frame Time", auto_frame_time_, [this](bool on) {
        auto_frame_time_ = on;
        if (on) canvas_->frame_time(false);
    }, "As selection changes, reframe the selected curves along the time axis");
    QAction* showResults = unavailable(view, "Show Results", true, true, false);
    Q_UNUSED(showResults);
    QAction* showBuf = check_action(view, "Show Buffer Curves", show_buffer_, [this](bool on) {
        show_buffer_ = on;
        canvas_->set_show_buffer_curves(on);
    }, "Display the original shape of edited curves");
    showBuf->setProperty("optionBox", true);
    check_action(view, "Show Play Range Shades", show_play_shades_, [this](bool on) {
        show_play_shades_ = on;
        canvas_->set_show_play_range_shades(on);
    }, "Shows the Graph Editor Play Range Shades");
    unavailable(view, "Lock Play Range Shades", false, true, false);
    check_action(view, "Highlight Affected Curves", highlight_affected_, [this](bool on) {
        highlight_affected_ = on;
        canvas_->set_highlight_affected_curves(on);
    }, "Highlights the curve segment affected by the selected key/tangent");
    check_action(view, "Show Pins", show_pins_, [this](bool on) {
        show_pins_ = on;
        if (panel_) panel_->set_show_pins(on);
    }, "Toggle display of pinning buttons in the outliner");
    view->addSeparator();
    QMenu* keysSub = sub_menu(view, "Keys");
    QActionGroup* keyDisplayGroup = new QActionGroup(this);
    keyDisplayGroup->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
    const QString keyDisplayLabels[3]{"Always", "Never", "Active Only"};
    for (int i = 0; i < 3; ++i) {
        QAction* a = keysSub->addAction(keyDisplayLabels[i]);
        a->setCheckable(true);
        a->setChecked(i == key_display_);
        keyDisplayGroup->addAction(a);
        connect(a, &QAction::triggered, this, [this, i] {
            key_display_ = i;
            canvas_->set_key_display(i);
        });
    }
    QMenu* tanDisplaySub = sub_menu(view, "Tangents");
    QActionGroup* tanDisplayGroup = new QActionGroup(this);
    tanDisplayGroup->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
    const QString tanDisplayLabels[3]{"Always", "Never", "On Active Keys"};
    for (int i = 0; i < 3; ++i) {
        QAction* a = tanDisplaySub->addAction(tanDisplayLabels[i]);
        a->setCheckable(true);
        a->setChecked(i == tangent_display_);
        tanDisplayGroup->addAction(a);
        connect(a, &QAction::triggered, this, [this, i] {
            tangent_display_ = i;
            canvas_->set_tangent_display(i);
        });
    }
    connect(keyDisplayGroup, &QActionGroup::triggered, this, [tanDisplaySub](QAction* a) {
        tanDisplaySub->setEnabled(a->text() != "Never");
    });
    check_action(view, "Infinity", show_infinity_, [this](bool on) {
        show_infinity_ = on;
        canvas_->set_show_infinity(on);
    }, "Display infinities");
    QMenu* nameSub = sub_menu(view, "Curve Name");
    QActionGroup* nameGroup = new QActionGroup(this);
    nameGroup->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
    for (int i = 0; i < 3; ++i) {
        QAction* a = nameSub->addAction(keyDisplayLabels[i]);
        a->setCheckable(true);
        a->setChecked(i == curve_name_display_);
        nameGroup->addAction(a);
        connect(a, &QAction::triggered, this, [this, i] {
            curve_name_display_ = i;
            canvas_->set_curve_name_display(i);
        });
    }
    QMenu* keyViewSub = sub_menu(view, "Key View");
    QActionGroup* keyViewGroup = new QActionGroup(this);
    keyViewGroup->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
    for (int i = 0; i < 2; ++i) {
        QAction* a = keyViewSub->addAction(i == 0 ? "Detailed" : "Simple");
        a->setCheckable(true);
        a->setChecked(i == (simple_key_view_ ? 1 : 0));
        keyViewGroup->addAction(a);
        connect(a, &QAction::triggered, this, [this, i] {
            simple_key_view_ = i == 1;
            canvas_->set_simple_key_view(simple_key_view_);
        });
    }
    QMenu* rulerSub = sub_menu(view, "Time Ruler Placement");
    QActionGroup* rulerGroup = new QActionGroup(this);
    rulerGroup->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
    for (int i = 0; i < 2; ++i) {
        QAction* a = rulerSub->addAction(i == 0 ? "Top" : "Bottom");
        a->setCheckable(true);
        a->setChecked(i == (ruler_top_ ? 0 : 1));
        rulerGroup->addAction(a);
        connect(a, &QAction::triggered, this, [this, i] {
            ruler_top_ = i == 0;
            canvas_->set_ruler_top(ruler_top_);
        });
    }
    QMenu* themeSub = sub_menu(view, "Theme");
    const QStringList themeNames{"Dark", "Light", "TRS Distinct", "Colorblind Compatible", "Classic"};
    for (int i = 0; i < themeNames.size(); ++i) plain_action(themeSub, themeNames.at(i), [this, i] { apply_theme(i); });
    themeSub->addSeparator();
    unavailable(themeSub, "Color Preferences");
    plain_action(themeSub, "Export Current Theme", [this] {
        QString txt = QString("graphEditorTheme=%1").arg(theme_);
        QApplication::clipboard()->setText(txt);
        log("Graph Editor theme exported to clipboard: " + txt);
    });
    view->addSeparator();
    QActionGroup* viewModeGroup = new QActionGroup(this);
    viewModeGroup->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
    const QString modeLabels[3]{"Absolute View", "Stacked View", "Normalized View"};
    const QString modeKeys[3]{"1", "2", "3"};
    for (int i = 0; i < 3; ++i) {
        QAction* a = viewModeGroup->addAction(modeLabels[i]);
        a->setCheckable(true);
        a->setChecked(i == int(display_));
        a->setShortcut(QKeySequence(modeKeys[i]));
        menu_display_actions_[i] = a;
        connect(a, &QAction::triggered, this, [this, i] { set_view_mode(CurveDisplay(i)); });
    }
    for (QAction* a : viewModeGroup->actions()) view->addAction(a);
    renormalize_action_ = add_tip(plain_action(view, "Renormalize", [this] { canvas_->renormalize(); }), "Recalculate curve normalization");
    renormalize_action_->setEnabled(display_ == CurveDisplay::Normalized);
    view->addSeparator();
    check_action(view, "Simple Toolbar", simple_toolbar_, [this](bool on) {
        simple_toolbar_ = on;
        for (QAction* a : simple_extra_actions_) a->setVisible(!on);
        if (tool_bar_) tool_bar_->update();
    }, "Switch between simple and detailed toolbar");
    view->addSeparator();
    unavailable(view, "Channel Sets", false, true, false);

    // ---------------- Select ----------------
    QMenu* select = menu("Select");
    QAction* allAct = add_tip(select->addAction("All"), "Enable selection of curves, keys, and tangents");
    QAction* onlyCurveAct = add_tip(select->addAction("Only Curve"), "Enable selection of curves only");
    select->addSeparator();
    QAction* selCurve = check_action(select, "Curve", true, nullptr, "Control whether curves are selectable");
    QAction* selKey = check_action(select, "Key", true, nullptr, "Control whether keys are selectable");
    QAction* selIn = check_action(select, "In Tangent", true, nullptr, "Control whether in tangents are selectable");
    QAction* selOut = check_action(select, "Out Tangent", true, nullptr, "Control whether out tangents are selectable");
    auto apply_mask = [this, selCurve, selKey, selIn, selOut] {
        if (canvas_) canvas_->set_selection_mask(selCurve->isChecked(), selKey->isChecked(), selIn->isChecked(), selOut->isChecked());
    };
    for (QAction* a : {selCurve, selKey, selIn, selOut})
        connect(a, &QAction::toggled, this, [apply_mask](bool) { apply_mask(); });
    connect(allAct, &QAction::triggered, this, [selCurve, selKey, selIn, selOut, apply_mask] {
        QSignalBlocker b1(selCurve), b2(selKey), b3(selIn), b4(selOut);
        selCurve->setChecked(true); selKey->setChecked(true); selIn->setChecked(true); selOut->setChecked(true);
        apply_mask();
    });
    connect(onlyCurveAct, &QAction::triggered, this, [selCurve, selKey, selIn, selOut, apply_mask] {
        QSignalBlocker b1(selCurve), b2(selKey), b3(selIn), b4(selOut);
        selCurve->setChecked(true); selKey->setChecked(false); selIn->setChecked(false); selOut->setChecked(false);
        apply_mask();
    });
    select->addSeparator();
    check_action(select, "Pre-Select Highlight", false, [this](bool on) { canvas_->set_pre_select_highlight(on); }, "Enable the pre-selection highlight");
    check_action(select, "Prefer Selected Curves", false, [this](bool on) { canvas_->set_prefer_selected_curves(on); }, "Limits selection to only the curves with active keyframes or tangents (normal selection if no active curves)");
    QAction* snapSel = check_action(select, "Snap time to selection", false, [this](bool on) { canvas_->set_snap_time_to_selection(on); });
    snapSel->setShortcut(QKeySequence("Alt+/"));

    // ---------------- Curves ----------------
    QMenu* curves = menu("Curves");
    const QList<QPair<QString, QString>> infinities{{"Cycle", "cycle"}, {"Cycle with Offset", "cycleRelative"}, {"Oscillate", "oscillate"}, {"Linear", "linear"}, {"Constant", "constant"}};
    auto make_inf_menu = [&](const QString& title, bool pre) {
        QMenu* m = sub_menu(curves, title);
        QActionGroup* g = new QActionGroup(this);
        g->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
        for (auto& inf : infinities) {
            QAction* a = m->addAction(inf.first);
            a->setCheckable(true);
            a->setData(inf.second);
            a->setChecked(inf.second == "constant");
            g->addAction(a);
            QString val = inf.second;
            connect(a, &QAction::triggered, this, [this, pre, val] { set_infinity_targets(pre ? "pre" : "post", val); });
        }
        connect(m, &QMenu::aboutToShow, this, [this, g, pre] {
            QJsonArray cs = target_curves();
            if (cs.isEmpty()) return;
            QJsonObject q{{"args", QJsonArray{cs.at(0).toString()}}, {"query", true}};
            q[pre ? "preInfinite" : "postInfinite"] = true;
            QJsonArray res = ask("setInfinity", q).toArray();
            if (!res.isEmpty()) {
                QString v = res.at(0).toString();
                for (QAction* a : g->actions())
                    if (a->data().toString() == v) a->setChecked(true);
            }
        });
        return m;
    };
    make_inf_menu("Pre Infinity", true);
    make_inf_menu("Post Infinity", false);
    curves->addSeparator();
    QAction* isolateAct = check_action(curves, "Isolate Curve", false, [this](bool on) { isolate(on); }, "Isolate curve display");
    Q_UNUSED(isolateAct);
    unavailable(curves, "Bake Channel", true);
    plain_action(curves, "Mute Channel", [this] { mute_selected(true); }, "Select a channel to mute");
    plain_action(curves, "Unmute Channel", [this] { mute_selected(false); }, "Select a channel to unmute");
    QAction* lockCh = plain_action(curves, "Lock Channel", [this] { lock_selected(true); }, "Select a channel to lock");
    lockCh->setShortcut(QKeySequence("H"));
    QAction* unlockCh = plain_action(curves, "Unlock Channel", [this] { lock_selected(false); }, "Select a channel to unlock");
    unlockCh->setShortcut(QKeySequence("J"));
    plain_action(curves, "Pin Channel", [this] { pin_selected(true); }, "Select a channel to pin");
    plain_action(curves, "Unpin Channel", [this] { pin_selected(false); }, "Select a channel to unpin");
    section_label(curves, "Curve Filters");
    opt_action(curves, "Smooth Filter (Butterworth)", [this] { filter_targets("butterworth"); });
    plain_action(curves, "Euler Filter", [this] { filter_targets("euler"); });
    opt_action(curves, "Key Reducer Filter", [this] { filter_targets("keyReducer"); });
    opt_action(curves, "Smooth Filter (Gaussian)", [this] { filter_targets("gaussian"); });
    opt_action(curves, "Peak Removal Filter", [this] { filter_targets("peakRemover"); });
    opt_action(curves, "Key Sync Filter", [this] { filter_targets("keySync"); });
    opt_action(curves, "Resample Curve", [this] { filter_targets("resample", QJsonObject{{"period", 1.0 / 24.0}, {"keepKeysOnFrame", true}}); });
    opt_action(curves, "Simplify Curve", [this] { filter_targets("simplify"); });
    unavailable(curves, "Clamp Curves", true);
    unavailable(curves, "Offset Curves", true);
    section_label(curves, "Rotate Order");
    unavailable(curves, "Reorder Rotation...");
    QMenu* rotInterp = sub_menu(curves, "Change Rotation Interp");
    const QList<QPair<QString, QString>> rotChoices{{"Independent Euler", "none"}, {"Synchronized Euler", "euler"}, {"Quaternion Slerp", "quaternionSlerp"}, {"Quaternion Cubic", "quaternionSquad"}, {"Quaternion Tangent Dependent", "quaternion"}};
    for (auto& rc : rotChoices) {
        QString mode = rc.second;
        plain_action(rotInterp, rc.first, [this, mode] {
            QJsonArray cs = target_curves();
            if (!cs.isEmpty()) {
                exec("rotationInterpolation", QJsonObject{{"args", cs}, {"convert", mode}});
                refresh();
            }
        });
    }
    curves->addSeparator();
    unavailable(curves, "Spreadsheet...");
    QMenu* bufferSub = sub_menu(curves, "Buffer Curve");
    plain_action(bufferSub, "Snapshot", [on_curve_cmd] { on_curve_cmd("bufferCurve", QJsonObject{{"overwrite", true}}); });
    plain_action(bufferSub, "Reference", [on_curve_cmd] { on_curve_cmd("bufferCurve", QJsonObject{{"useReferencedCurve", true}}); });
    plain_action(curves, "Swap Buffer Curve", [on_curve_cmd] { on_curve_cmd("bufferCurve", QJsonObject{{"swap", true}}); });
    curves->addSeparator();
    QMenu* defWeight = sub_menu(curves, "Default Tangent Weight");
    QActionGroup* weightGroup = new QActionGroup(this);
    weightGroup->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
    for (int i = 0; i < 2; ++i) {
        QAction* a = defWeight->addAction(i == 0 ? "Non-weighted Tangents" : "Weighted Tangents");
        a->setCheckable(true);
        a->setChecked(i == 0);
        weightGroup->addAction(a);
        bool w = i == 1;
        connect(a, &QAction::triggered, this, [w] { exec("keyTangent", QJsonObject{{"global", true}, {"weightedTangents", w}}); });
    }
    connect(defWeight, &QMenu::aboutToShow, this, [weightGroup] {
        bool w = ask("keyTangent", QJsonObject{{"query", true}, {"global", true}, {"weightedTangents", true}}).toBool();
        weightGroup->actions().at(w ? 1 : 0)->setChecked(true);
    });
    plain_action(curves, "Non-weighted Tangents", [on_curve_cmd] { on_curve_cmd("keyTangent", QJsonObject{{"edit", true}, {"weightedTangents", false}}); });
    plain_action(curves, "Weighted Tangents", [on_curve_cmd] { on_curve_cmd("keyTangent", QJsonObject{{"edit", true}, {"weightedTangents", true}}); });

    // ---------------- Keys ----------------
    QMenu* keys = menu("Keys");
    opt_action(keys, "Insert Key Tool", [this] { CurveCanvas::set_tool("insert"); update_toolbar_state(); });
    opt_action(keys, "Add Key Tool", [this] { CurveCanvas::set_tool("set"); update_toolbar_state(); });
    keys->addSeparator();
    QAction* mark_convert_to_key = plain_action(keys, "Convert to Key", [breakdown] { breakdown(false); });
    QAction* mark_convert_to_breakdown = plain_action(keys, "Convert to Breakdown", [breakdown] { breakdown(true); });
    QAction* mark_add_inbetween = plain_action(keys, "Add Inbetween", [this] { add_inbetween(1); });
    QAction* mark_remove_inbetween = plain_action(keys, "Remove Inbetween", [this] { add_inbetween(-1); });
    unavailable(keys, "Mute Key");
    unavailable(keys, "Unmute Key");
    keys->addSeparator();
    QMenu* removeKey = sub_menu(keys, "Remove Key");
    opt_action(removeKey, "Unsnapped", [this] {
        delete_keys_in_view([](const CurveView& c, int ki) {
            if (ki >= c.keys.size()) return false;
            double t = c.keys[ki][0];
            return std::abs(t - std::round(t)) > 1e-6;
        });
    });
    opt_action(removeKey, "Before Current Frame", [this] {
        double now = canvas_->time();
        delete_keys_in_view([now](const CurveView& c, int ki) { return ki < c.keys.size() && c.keys[ki][0] < now - 1e-6; });
    });
    opt_action(removeKey, "After Current Frame", [this] {
        double now = canvas_->time();
        delete_keys_in_view([now](const CurveView& c, int ki) { return ki < c.keys.size() && c.keys[ki][0] > now + 1e-6; });
    });
    opt_action(removeKey, "Outside Selected Range", [this] {
        auto sel = canvas_->selected_times();
        if (sel.isEmpty()) return;
        double lo = sel[0].second, hi = sel[0].second;
        for (auto& s : sel) { lo = qMin(lo, s.second); hi = qMax(hi, s.second); }
        delete_keys_in_view([lo, hi](const CurveView& c, int ki) {
            if (ki >= c.keys.size()) return false;
            double t = c.keys[ki][0];
            return t < lo - 1e-6 || t > hi + 1e-6;
        });
    });
    unavailable(removeKey, "Ripple Delete", true);
    opt_action(removeKey, "Redundant Keys", [this] { filter_targets("simplify", QJsonObject{{"tolerance", 0.01}, {"timeTolerance", 0.05}}); });

    // ---------------- Tangents ----------------
    QMenu* tangents = menu("Tangents");
    QMenu* autoMenu = sub_menu(tangents, "Auto");
    const QList<QPair<QString, QString>> autoChoices{{"Auto Span", "auto"}, {"Auto Ease", "autoease"}, {"Auto Mix", "automix"}};
    for (auto& ac : autoChoices) {
        QString type = ac.second;
        plain_action(autoMenu, ac.first, [this, type] { set_tangents(type, type); });
    }
    opt_action(autoMenu, "Auto Custom", [this] { set_tangents("autocustom", "autocustom"); });
    QAction* mark_spline = plain_action(tangents, "Spline", [this] { set_tangents("spline", "spline"); });
    QAction* mark_linear = plain_action(tangents, "Linear", [this] { set_tangents("linear", "linear"); });
    QAction* mark_clamped = plain_action(tangents, "Clamped", [this] { set_tangents("clamped", "clamped"); });
    QAction* mark_stepped = plain_action(tangents, "Stepped", [this] { set_tangents_side(true, "step"); });
    QAction* mark_stepped_next = plain_action(tangents, "Stepped Next", [this] { set_tangents_side(true, "stepnext"); });
    QAction* mark_flat = plain_action(tangents, "Flat", [this] { set_tangents("flat", "flat"); });
    QAction* mark_fixed = plain_action(tangents, "Fixed", [this] { set_tangents("fixed", "fixed"); });
    QAction* mark_plateau = plain_action(tangents, "Plateau", [this] { set_tangents("plateau", "plateau"); });
    // Clockwise from north. Reuse the menu bar actions, including the outgoing-only stepped types.
    auto item = [this](QAction* action, int dir, const QString& option = {}) {
        MarkItem mark{action->text(), dir, [a = QPointer<QAction>(action)] { if (a) a->trigger(); }};
        if (!option.isEmpty()) {
            mark.label += " Keys";
            mark.option = [this, option] {
                sync_selection();
                mel("perform" + option + R"(KeyArgList 1 {"4", ""};)");
            };
        }
        return mark;
    };
    MarkItem left{"Keys", 6, {}};
    left.sub = {item(mark_delete, 0, "Clear"), item(mark_convert_to_key, 1),
                item(mark_paste, 2, "Paste"), item(mark_add_inbetween, 3),
                item(mark_copy, 4, "Copy"), item(mark_remove_inbetween, 5),
                item(mark_cut, 6, "Cut"), item(mark_convert_to_breakdown, 7)};
    MarkItem right{"Tangents", 2, {}};
    right.sub = {item(mark_spline, 0), item(mark_fixed, 1), item(mark_flat, 2), item(mark_plateau, 3),
                 item(mark_linear, 4), item(mark_stepped_next, 5), item(mark_clamped, 6), item(mark_stepped, 7)};
    connect(canvas_, &CurveCanvas::markingMenuRequested, this, [this, left, right](QPoint global) {
        MarkingMenu::show_at(global, {left, right}, window(), false, false, canvas_);
    });

    tangents->addSeparator();
    auto make_side_tan_menu = [&](const QString& title, bool outOnly) {
        QMenu* m = sub_menu(tangents, title);
        QMenu* autoSub = sub_menu(m, "Auto");
        for (auto& ac : autoChoices) {
            QString type = ac.second;
            plain_action(autoSub, ac.first, [this, outOnly, type] { set_tangents_side(outOnly, type); });
        }
        opt_action(autoSub, "Auto Custom", [this, outOnly] { set_tangents_side(outOnly, "autocustom"); });
        const QList<QPair<QString, QString>> types{{"Spline", "spline"}, {"Linear", "linear"}, {"Clamped", "clamped"}, {"Stepped", "step"}, {"Stepped Next", "stepnext"}, {"Flat", "flat"}, {"Fixed", "fixed"}, {"Plateau", "plateau"}};
        for (auto& t : types) {
            QString type = t.second;
            plain_action(m, t.first, [this, outOnly, type] { set_tangents_side(outOnly, type); });
        }
    };
    make_side_tan_menu("In Tangent", false);
    make_side_tan_menu("Out Tangent", true);
    tangents->addSeparator();
    auto make_default_tan_menu = [&](const QString& title, bool out) {
        QMenu* m = sub_menu(tangents, title);
        QActionGroup* g = new QActionGroup(this);
        g->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
        const QList<QPair<QString, QString>> items = out
            ? QList<QPair<QString, QString>>{{"Auto Span", "auto"}, {"Auto Ease", "autoease"}, {"Auto Mix", "automix"}, {"Auto Custom", "autocustom"}, {"Spline", "spline"}, {"Linear", "linear"}, {"Clamped", "clamped"}, {"Flat", "flat"}, {"Plateau", "plateau"}, {"Stepped", "step"}}
            : QList<QPair<QString, QString>>{{"Auto Span", "auto"}, {"Auto Ease", "autoease"}, {"Auto Mix", "automix"}, {"Auto Custom", "autocustom"}, {"Spline", "spline"}, {"Linear", "linear"}, {"Clamped", "clamped"}, {"Flat", "flat"}, {"Plateau", "plateau"}};
        for (auto& it : items) {
            QAction* a = m->addAction(it.first);
            a->setCheckable(true);
            a->setData(it.second);
            g->addAction(a);
            QString type = it.second;
            connect(a, &QAction::triggered, this, [out, type] {
                QJsonObject call{{"global", true}};
                call[out ? "outTangentType" : "inTangentType"] = type;
                exec("keyTangent", call);
            });
            if (it.second == (out ? "linear" : "clamped")) a->setChecked(true);
        }
        connect(m, &QMenu::aboutToShow, this, [g, out] {
            QJsonObject q{{"query", true}, {"global", true}};
            q[out ? "outTangentType" : "inTangentType"] = true;
            QString cur = ask("keyTangent", q).toString();
            for (QAction* a : g->actions())
                if (a->data().toString() == cur) a->setChecked(true);
        });
        return m;
    };
    make_default_tan_menu("Default In Tangent", false);
    make_default_tan_menu("Default Out Tangent", true);
    tangents->addSeparator();
    plain_action(tangents, "Break Tangents", [on_key_cmd] { on_key_cmd("keyTangent", QJsonObject{{"edit", true}, {"lock", false}}); });
    plain_action(tangents, "Unify Tangents", [on_key_cmd] { on_key_cmd("keyTangent", QJsonObject{{"edit", true}, {"unify", true}}); });
    tangents->addSeparator();
    plain_action(tangents, "Lock Tangent Length", [on_key_cmd] { on_key_cmd("keyTangent", QJsonObject{{"edit", true}, {"weightLock", true}}); });
    plain_action(tangents, "Free Tangent Length", [on_key_cmd] { on_key_cmd("keyTangent", QJsonObject{{"edit", true}, {"weightLock", false}}); });

    // ---------------- List ----------------
    QMenu* list = menu("List");
    auto_load_menu_action_ = check_action(list, "Auto Load Selected Objects", auto_load_, [this](bool on) {
        auto_load_ = on;
        if (auto_load_action_) { QSignalBlocker b(auto_load_action_); auto_load_action_->setChecked(on); }
        if (load_selected_action_) load_selected_action_->setEnabled(!on);
        if (add_selected_action_) add_selected_action_->setEnabled(!on);
        bookmark_override_ = false;
        override_nodes_.clear();
        if (on) refresh();
        else if (panel_) loaded_nodes_ = panel_->object_paths();
    }, "Auto load curves for selected objects into the Graph Editor");
    load_selected_action_ = add_tip(plain_action(list, "Load Selected Objects", [this] {
        load_armed_ = true;
        merge_load_ = false;
        refresh();
    }), "Load curves for selected objects into the Graph Editor");
    add_selected_action_ = add_tip(plain_action(list, "Add Selected Objects", [this] {
        load_armed_ = true;
        merge_load_ = true;
        refresh();
    }), "Add curves for selected objects into the Graph Editor");
    load_selected_action_->setEnabled(false);
    add_selected_action_->setEnabled(false);
    QMenu* bookmarks = sub_menu(list, "Bookmarks");
    opt_action(bookmarks, "Bookmark Current Objects", [this] {
        if (!panel_) return;
        for (const QString& p : panel_->object_paths())
            if (!bookmarked_objects_.contains(p)) bookmarked_objects_ << p;
    });
    opt_action(bookmarks, "Bookmark Selected Curves", [this] {
        QSet<QString> names = panel_ ? panel_->selected_curves() : QSet<QString>{};
        if (names.isEmpty()) names = target_curve_set();
        for (const QString& n : names) {
            const QPair<QString, QString> entry{n, curve_driven_node(n, canvas_->curves())};
            if (!bookmarked_curves_.contains(entry)) bookmarked_curves_ << entry;
        }
    });
    plain_action(bookmarks, "Remove All Bookmarks", [this] { bookmarked_objects_.clear(); bookmarked_curves_.clear(); });
    connect(bookmarks, &QMenu::aboutToShow, this, [this, bookmarks] {
        const QList<QAction*> old = bookmarks->actions();
        for (QAction* a : old)
            if (a->property("bookmarkEntry").toBool()) {
                bookmarks->removeAction(a);
                a->deleteLater();
            }
        if (!bookmarked_objects_.isEmpty() || !bookmarked_curves_.isEmpty()) {
            QAction* sep = bookmarks->addSeparator();
            sep->setProperty("bookmarkEntry", true);
        }
        for (const QString& p : bookmarked_objects_) {
            QAction* a = bookmarks->addAction("Objects: " + p);
            a->setProperty("bookmarkEntry", true);
            connect(a, &QAction::triggered, this, [this, p] {
                if (auto_load_) {
                    override_nodes_ = {p};
                    bookmark_override_ = true;
                    last_scene_selection_ = scene_selection_names();
                    refresh();
                } else {
                    loaded_nodes_ = {p};
                    refresh();
                }
                QSet<QString> curves;
                for (const CurveView& cv : canvas_->curves())
                    if (cv.node == p) curves.insert(cv.curve);
                if (!curves.isEmpty()) panel_->select_curves(curves);
            });
        }
        for (const QPair<QString, QString>& bookmark : bookmarked_curves_) {
            const QString curve = bookmark.first;
            QAction* a = bookmarks->addAction("Curves: " + curve);
            a->setProperty("bookmarkEntry", true);
            connect(a, &QAction::triggered, this, [this, curve, savedNode = bookmark.second] {
                const QString node = savedNode.isEmpty() ? curve_driven_node(curve, canvas_->curves()) : savedNode;
                if (auto_load_) {
                    if (!node.isEmpty()) {
                        override_nodes_ = {node};
                        bookmark_override_ = true;
                        last_scene_selection_ = scene_selection_names();
                        refresh();
                    }
                } else if (!node.isEmpty()) {
                    loaded_nodes_ = {node};
                    refresh();
                }
                bool live = false;
                for (const CurveView& cv : canvas_->curves())
                    if (cv.curve == curve) { live = true; break; }
                if (live) panel_->select_curves({curve});
            });
        }
    });
    list->addSeparator();
    unavailable(list, "Show Upstream Curves", false, true, true);
    QMenu* shapesMenu = sub_menu(list, "Show Animated Shapes");
    QActionGroup* shapesGroup = new QActionGroup(this);
    shapesGroup->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
    const QStringList shapeLabels{"All", "One", "None"};
    for (int i = 0; i < 3; ++i) {
        QAction* a = shapesMenu->addAction(shapeLabels.at(i));
        a->setCheckable(true);
        a->setChecked(i == animated_shapes_);
        shapesGroup->addAction(a);
        connect(a, &QAction::triggered, this, [this, i] {
            animated_shapes_ = i;
            if (panel_) panel_->set_show_animated_shapes(i);
            refresh();
        });
    }

    // ---------------- Show ----------------
    QMenu* show = menu("Show");
    QMenu* objectsMenu = sub_menu(show, "Objects");
    plain_action(objectsMenu, "Clear Below", [this] {
        show_obj_filters_.clear();
        for (QAction* a : show_obj_actions_) { QSignalBlocker b(a); a->setChecked(false); }
        if (panel_) panel_->set_object_filters(show_obj_filters_, invert_shown_);
    });
    objectsMenu->addSeparator();
    const QList<QPair<QString, QString>> objKinds{
        {"Asset", "asset"}, {"Geometry", "geometry"}, {"NURBS Objects", "nurbs"}, {"Polygon Objects", "polygon"},
        {"Subdiv Objects", "subdiv"}, {"GPU Cache", "gpuCache"}, {"Cameras", "cameras"}, {"Joints", "joints"},
        {"IkHandles", "ikHandles"}, {"Characters", "characters"}, {"Clips", "clips"}, {"Sets", "sets"}, {"MASH", "mash"}};
    for (auto& k : objKinds) {
        QString key = k.second;
        QAction* a = check_action(objectsMenu, k.first, false, [this, key](bool on) {
            if (on) show_obj_filters_.insert(key);
            else show_obj_filters_.remove(key);
            if (panel_) panel_->set_object_filters(show_obj_filters_, invert_shown_);
        });
        show_obj_actions_.insert(key, a);
    }
    QMenu* attrsMenu = sub_menu(show, "Attributes");
    plain_action(attrsMenu, "Clear Below", [this] {
        show_attr_filters_.clear();
        for (QAction* a : show_attr_actions_) { QSignalBlocker b(a); a->setChecked(false); }
        if (panel_) panel_->set_attr_filters(show_attr_filters_, invert_shown_);
    });
    attrsMenu->addSeparator();
    const QList<QPair<QString, QString>> attrKinds{
        {"Hidden", "hidden"}, {"Driven by Anim Curve", "animCurve"}, {"Driven by Expression", "expression"},
        {"Driven by Driven Key", "drivenKey"}, {"Keyable", "keyable"}, {"Scale", "scale"}, {"Rotate", "rotate"},
        {"Translate", "translate"}, {"Scale Rotate Translate", "srt"}, {"User Defined", "userDefined"}, {"Published", "published"}};
    for (auto& k : attrKinds) {
        QString key = k.second;
        if (key == "expression" || key == "published") {
            unavailable(attrsMenu, k.first, false, true, false);
            continue;
        }
        QAction* a = check_action(attrsMenu, k.first, false, [this, key](bool on) {
            if (on) show_attr_filters_.insert(key);
            else show_attr_filters_.remove(key);
            if (panel_) panel_->set_attr_filters(show_attr_filters_, invert_shown_);
        });
        show_attr_actions_.insert(key, a);
    }
    show->addSeparator();
    invert_shown_action_ = check_action(show, "Invert Shown", invert_shown_, [this](bool on) {
        invert_shown_ = on;
        if (panel_) {
            panel_->set_object_filters(show_obj_filters_, invert_shown_);
            panel_->set_attr_filters(show_attr_filters_, invert_shown_);
        }
    });
    plain_action(show, "Show All", [this] {
        show_obj_filters_.clear();
        show_attr_filters_.clear();
        invert_shown_ = false;
        for (QAction* a : show_obj_actions_) { QSignalBlocker b(a); a->setChecked(false); }
        for (QAction* a : show_attr_actions_) { QSignalBlocker b(a); a->setChecked(false); }
        if (invert_shown_action_) { QSignalBlocker b(invert_shown_action_); invert_shown_action_->setChecked(false); }
        if (panel_) {
            panel_->set_object_filters(show_obj_filters_, false);
            panel_->set_attr_filters(show_attr_filters_, false);
        }
    });
    show->addSeparator();
    plain_action(show, "Show Selected Type(s)", [this] {
        if (!panel_ || !canvas_) return;
        QStringList paths = panel_->selected_object_paths();
        if (paths.isEmpty()) paths = panel_->object_paths();
        if (paths.isEmpty()) return;
        QString path = paths.first();
        QString type = ask("nodeType", QJsonObject{{"args", QJsonArray{path}}}).toString();
        auto addKind = [&](const QString& k) {
            show_obj_filters_.insert(k);
            if (QAction* a = show_obj_actions_.value(k)) { QSignalBlocker b(a); a->setChecked(true); }
        };
        if (type == "joint") addKind("joints");
        else if (type == "ikHandle" || type == "ikEffector") addKind("ikHandles");
        else if (type == "objectSet") addKind("sets");
        else {
            if (type == "mesh" || type == "nurbsCurve" || type == "nurbsSurface" || type.contains("subdiv")) addKind("geometry");
            if (QStringList{"mesh", "nurbsCurve", "nurbsSurface"}.contains(type)) addKind("polygon");
        }
        for (const QJsonValue& sh : ask("listRelatives", QJsonObject{{"args", QJsonArray{path}}, {"shapes", true}}).toArray()) {
            QString st = ask("nodeType", QJsonObject{{"args", QJsonArray{sh.toString()}}}).toString();
            if (st == "mesh") { addKind("geometry"); addKind("polygon"); }
            else if (st.startsWith("nurbs")) { addKind("geometry"); addKind("nurbs"); }
            else if (st.contains("subdiv")) { addKind("geometry"); addKind("subdiv"); }
            else if (st == "camera") { addKind("geometry"); addKind("cameras"); }
            else if (st == "gpuCache") addKind("gpuCache");
        }
        if (panel_) panel_->set_object_filters(show_obj_filters_, invert_shown_);
    });
    unavailable(show, "Select Attributes...");
    unavailable(show, "Create Entry...");
    unavailable(show, "Delete Entry...");
    show->addSeparator();
    unavailable(show, "Show Auxiliary Nodes", false, true, false);
    unavailable(show, "Auxiliary Nodes...");

    // ---------------- Help ----------------
    QMenu* help = menu("Help");
    QAction* searchAct = plain_action(help, "Search", [this] { if (panel_) panel_->focus_search(); });
    searchAct->setShortcut(QKeySequence("Ctrl+F"));
    unavailable(help, "Find Menu");
    QAction* mayaHelp = plain_action(help, "Maya Help", [] { QDesktopServices::openUrl(QUrl("https://srlegrand.github.io/Aztek/")); });
    mayaHelp->setShortcut(QKeySequence("F1"));
    QMenu* whatsNew = sub_menu(help, "What's New");
    plain_action(whatsNew, "List of What's New", [] { QDesktopServices::openUrl(QUrl("https://github.com/srlegrand/Aztek/releases")); });
    unavailable(whatsNew, "Highlight What's New", false, true, true);
    help->addSeparator();
    plain_action(help, "Help on Graph Editor", [] { QDesktopServices::openUrl(QUrl("https://github.com/srlegrand/Aztek/tree/main/docs")); });
    help->addSeparator();
    plain_action(help, "MEL Command Reference", [] { QDesktopServices::openUrl(QUrl("https://github.com/srlegrand/Aztek/blob/main/docs/COMMANDS.md")); });
    plain_action(help, "Python Command Reference", [] { QDesktopServices::openUrl(QUrl("https://github.com/srlegrand/Aztek/blob/main/docs/COMMANDS.md")); });
    unavailable(help, "Node and Attribute Reference");
    help->addSeparator();
    plain_action(help, "Maya Home Page", [] { QDesktopServices::openUrl(QUrl("https://srlegrand.github.io/Aztek/")); });
}

QStringList GraphEditor::selectedCurves() const {
    QStringList out;
    if (panel_) {
        out = panel_->selected_curves().values();
        out.sort();
    }
    return out;
}

QVector<CurveView> GraphEditor::curves_from_json(const QJsonObject& r, QStringList* key_list) const {
    QVector<CurveView> curves;
    for (const QJsonValue& ov : r["objects"].toArray()) {
        QJsonObject o = ov.toObject();
        QString node = o["node"].toString();
        for (const QJsonValue& cv : o["curves"].toArray()) {
            QJsonObject c = cv.toObject();
            CurveView view;
            view.curve = c["curve"].toString();
            view.channel = c["channel"].toString();
            view.node = node;
            view.component = c["component"].toInt(-1);
            view.attrName = base_channel(view.channel);
            view.color = channel_color(view.attrName, view.component);
            // A colour curveRGBColor set for the curve.
            if (c.contains("rgb")) {
                QJsonArray rgb = c["rgb"].toArray();
                if (rgb.size() >= 3) view.color = QColor::fromRgbF(float(rgb[0].toDouble()), float(rgb[1].toDouble()), float(rgb[2].toDouble()));
            }
            for (const QJsonValue& s : c["samples"].toArray()) view.samples.append(QPointF(s[0].toDouble(), s[1].toDouble()));
            for (const QJsonValue& s : c["buffer"].toArray()) view.buffer.append(QPointF(s[0].toDouble(), s[1].toDouble()));
            view.weighted = c["weighted"].toBool();
            for (const QJsonValue& k : c["keys"].toArray()) {
                QJsonArray ka = k.toArray();
                view.keys.append({ka[0].toDouble(), ka[1].toDouble(), ka[2].toDouble(), ka[3].toDouble()});
                view.handles.append({ka[7].toDouble(), ka[8].toDouble(), ka[9].toDouble(), ka[10].toDouble()});
                view.itt.append(ka[4].toString());
                view.ott.append(ka[5].toString());
                view.tanLock.append(ka.size() > 11 ? ka[11].toBool() : true);
                view.weightLock.append(ka.size() > 12 ? ka[12].toBool() : false);
            }
            view.plug = c["plug"].toString();
            view.clipCurve = c.contains("clip") || c.contains("clips");
            if (c.contains("curveType")) view.curveType = c["curveType"].toString();
            else view.curveType = ask("nodeType", QJsonObject{{"args", QJsonArray{view.curve}}}).toString();
            view.drivenKey = view.curveType.startsWith("animCurveU");
            if (c.contains("locked")) view.locked = c["locked"].toBool();
            else if (!view.plug.isEmpty()) view.locked = ask("getAttr", QJsonObject{{"args", QJsonArray{view.plug}}, {"lock", true}}).toBool();
            if (c.contains("muted")) view.muted = c["muted"].toBool();
            else if (!view.plug.isEmpty()) view.muted = ask("muteChannel", QJsonObject{{"args", QJsonArray{view.plug}}, {"query", true}}).toBool();
            // keyable/userDefined/hidden are filled in refresh() once per object from one listAttr pass.
            view.keyable = true;
            if (key_list) key_list->append(view.node + "|" + view.curve);
            curves.append(view);
        }
    }
    return curves;
}

QJsonArray GraphEditor::target_curves() const {
    QSet<QString> names = target_curve_set();
    QJsonArray out;
    if (canvas_) {
        for (const CurveView& c : canvas_->curves())
            if (names.contains(c.curve)) out.append(c.curve);
    }
    return out;
}

QSet<QString> GraphEditor::target_curve_set() const {
    QSet<QString> names;
    if (!canvas_) return names;
    for (auto& k : canvas_->selected_keys()) names.insert(k.first);
    if (names.isEmpty() && panel_) names = panel_->selected_curves();
    if (names.isEmpty()) names = canvas_->selected_curve_names();
    if (names.isEmpty())
        for (const CurveView& c : canvas_->curves())
            if (c.visible) names.insert(c.curve);
    return names;
}

QStringList GraphEditor::scene_selection_names() const {
    QStringList out;
    for (const QJsonValue& v : ask("ls", QJsonObject{{"selection", true}}).toArray()) out << v.toString();
    return out;
}

bool GraphEditor::sync_selection() {
    auto keys = canvas_->selected_times();
    ask("selectKey", QJsonObject{{"clear", true}});
    for (auto& k : keys) ask("selectKey", QJsonObject{{"args", QJsonArray{k.first}}, {"addTo", true}, {"time", k.second}});
    return !keys.isEmpty();
}

void GraphEditor::isolate(bool on) {
    isolate_ = on;
    update_visibility();
}

void GraphEditor::update_visibility() {
    if (!canvas_ || !panel_) return;
    QSet<QString> selected = panel_->selected_curves();
    QSet<QString> keyCurves;
    for (auto& k : canvas_->selected_keys()) keyCurves.insert(k.first);
    for (CurveView& c : canvas_->curves()) {
        // An empty outliner selection shows an empty graph, as in the reference.
        if (selected.isEmpty()) c.visible = false;
        else if (isolate_) c.visible = selected.contains(c.curve) || keyCurves.contains(c.curve);
        else c.visible = selected.contains(c.curve) || pinned_.contains(c.curve);
    }
    canvas_->set_active_curves(selected.isEmpty() ? keyCurves : selected);
    canvas_->refresh_maps();
    if (canvas_->prune_hidden_selection()) {
        update_stats();
        update_toolbar_state();
    }
    canvas_->update();
}

// The View > Theme presets keep their reference look under Aztek Classic, where they pick the Canvas and
// Channel Panel palette. In every other Aztek theme the base chrome, canvas and outliner follow that theme, while
// the presets still choose the curve/key semantic colours and key shape.
void GraphEditor::apply_theme(int theme) {
    theme_ = theme;
    if (canvas_) canvas_->set_theme(theme);
    if (panel_) panel_->set_theme(theme);
}

void GraphEditor::set_view_mode(CurveDisplay d) {
    display_ = d;
    if (canvas_) canvas_->set_display(d);
    for (int i = 0; i < 3; ++i) {
        if (display_actions_[i]) { QSignalBlocker b(display_actions_[i]); display_actions_[i]->setChecked(i == int(d)); }
        if (menu_display_actions_[i]) { QSignalBlocker b(menu_display_actions_[i]); menu_display_actions_[i]->setChecked(i == int(d)); }
    }
    if (renormalize_action_) renormalize_action_->setEnabled(d == CurveDisplay::Normalized);
}

void GraphEditor::set_tangents(const QString& in, const QString& out) {
    auto keys = canvas_->selected_keys();
    if (keys.isEmpty()) return;
    QJsonArray curves;
    QSet<QString> seen;
    for (const auto& k : keys)
        if (!seen.contains(k.first)) { seen.insert(k.first); curves.append(k.first); }
    if (!sync_selection()) return;
    // keyTangent freezes Fixed tangents from the current slope, unlike editKeys' raw type change.
    QJsonObject call{{"args", curves}, {"selected", true}, {"edit", true}};
    if (!in.isEmpty()) call["inTangentType"] = in;
    if (!out.isEmpty()) call["outTangentType"] = out;
    suppress_scene_refresh_ = true;
    exec("keyTangent", call);
    suppress_scene_refresh_ = false;
    refresh();
}

void GraphEditor::set_tangents_side(bool out_only, const QString& type) {
    if (out_only) set_tangents("", type);
    else set_tangents(type, "");
}

void GraphEditor::update_toolbar_state() {
    if (!canvas_) return;
    QString tool = CurveCanvas::tool();
    if (tool_actions_[0]) { QSignalBlocker b(tool_actions_[0]); tool_actions_[0]->setChecked(tool == "move"); }
    if (tool_actions_[1]) { QSignalBlocker b(tool_actions_[1]); tool_actions_[1]->setChecked(tool == "insert"); }
    if (tool_actions_[2]) { QSignalBlocker b(tool_actions_[2]); tool_actions_[2]->setChecked(tool == "region"); }
    auto keys = canvas_->selected_keys();
    if (keys.isEmpty()) {
        for (auto it = tangent_actions_.begin(); it != tangent_actions_.end(); ++it) {
            QSignalBlocker b(it.value());
            it.value()->setChecked(it.key() == "auto");
        }
        if (break_action_) { QSignalBlocker b(break_action_); break_action_->setChecked(false); }
        if (unify_action_) { QSignalBlocker b(unify_action_); unify_action_->setChecked(false); }
        if (free_action_) { QSignalBlocker b(free_action_); free_action_->setChecked(false); }
        if (lock_action_) { QSignalBlocker b(lock_action_); lock_action_->setChecked(false); }
        return;
    }
    QPair<QString, int> first = *std::min_element(keys.begin(), keys.end(), [](const QPair<QString, int>& a, const QPair<QString, int>& b) {
        if (a.first != b.first) return a.first < b.first;
        return a.second < b.second;
    });
    for (const CurveView& c : canvas_->curves()) {
        if (c.curve != first.first || first.second >= c.keys.size()) continue;
        QString itt = first.second < c.itt.size() ? c.itt[first.second] : QString();
        QString ott = first.second < c.ott.size() ? c.ott[first.second] : QString();
        QString match;
        if (itt == ott) match = itt;
        else if (itt == "step" || ott == "step" || itt == "stepnext" || ott == "stepnext") {
            if (tangent_actions_.contains("step")) match = "step";
        }
        for (auto it = tangent_actions_.begin(); it != tangent_actions_.end(); ++it) {
            QSignalBlocker b(it.value());
            it.value()->setChecked(!match.isEmpty() && it.key() == match);
        }
        if (first.second < c.tanLock.size()) {
            bool tl = c.tanLock[first.second];
            if (break_action_) { QSignalBlocker b(break_action_); break_action_->setChecked(!tl); }
            if (unify_action_) { QSignalBlocker b(unify_action_); unify_action_->setChecked(tl); }
        }
        if (first.second < c.weightLock.size()) {
            bool wl = c.weightLock[first.second];
            if (free_action_) { QSignalBlocker b(free_action_); free_action_->setChecked(!wl); }
            if (lock_action_) { QSignalBlocker b(lock_action_); lock_action_->setChecked(wl); }
        }
        break;
    }
}

void GraphEditor::update_stats() {
    if (!stats_t_ || !stats_v_ || !canvas_) return;
    auto keys = canvas_->selected_keys();
    if (keys.size() == 1) {
        for (const CurveView& c : canvas_->curves()) {
            if (c.curve == keys[0].first && keys[0].second < c.keys.size()) {
                double t = c.keys[keys[0].second][0], v = c.keys[keys[0].second][1];
                stats_t_->setText(QString::number(t, 'g', 6));
                stats_v_->setText(QString::number(v, 'g', 6));
                return;
            }
        }
    }
    stats_t_->clear();
    stats_v_->clear();
}

void GraphEditor::set_infinity_targets(const QString& which, const QString& value) {
    QJsonArray cs = target_curves();
    if (cs.isEmpty()) return;
    QJsonObject call{{"args", cs}};
    call[which == "pre" ? "preInfinite" : "postInfinite"] = value;
    exec("setInfinity", call);
    refresh();
}

void GraphEditor::filter_targets(const QString& filter, QJsonObject extra) {
    QJsonArray cs = target_curves();
    if (cs.isEmpty()) return;
    extra["args"] = cs;
    extra["filter"] = filter;
    if (!canvas_->selected_keys().isEmpty() && sync_selection()) extra["selectedKeys"] = true;
    exec("filterCurve", extra);
    refresh();
}

void GraphEditor::lock_selected(bool lock) {
    QSet<QString> names = panel_ ? panel_->selected_curves() : QSet<QString>{};
    if (names.isEmpty())
        for (auto& k : canvas_->selected_keys()) names.insert(k.first);
    if (names.isEmpty()) return;
    QStringList plugs;
    for (const CurveView& c : canvas_->curves())
        if (names.contains(c.curve) && !c.plug.isEmpty()) plugs << c.plug;
    suppress_scene_refresh_ = true;
    for (const QString& plug : plugs)
        exec("setAttr", QJsonObject{{"args", QJsonArray{plug}}, {"lock", lock}});
    suppress_scene_refresh_ = false;
    refresh();
}

void GraphEditor::mute_selected(bool mute) {
    QSet<QString> names = panel_ ? panel_->selected_curves() : QSet<QString>{};
    if (names.isEmpty())
        for (auto& k : canvas_->selected_keys()) names.insert(k.first);
    if (names.isEmpty()) return;
    QStringList plugs;
    for (const CurveView& c : canvas_->curves())
        if (names.contains(c.curve) && !c.plug.isEmpty()) plugs << c.plug;
    suppress_scene_refresh_ = true;
    for (const QString& plug : plugs) {
        QJsonObject call{{"args", QJsonArray{plug}}};
        if (!mute) call["disable"] = true;
        exec("muteChannel", call);
    }
    suppress_scene_refresh_ = false;
    refresh();
}

void GraphEditor::pin_selected(bool pin) {
    QSet<QString> names = panel_ ? panel_->selected_curves() : QSet<QString>{};
    if (names.isEmpty())
        for (auto& k : canvas_->selected_keys()) names.insert(k.first);
    if (names.isEmpty()) return;
    for (const QString& n : names) {
        if (pin) pinned_.insert(n);
        else pinned_.remove(n);
    }
    if (panel_) panel_->set_pinned(pinned_);
    update_visibility();
    update_toolbar_state();
}

void GraphEditor::delete_keys_in_view(const std::function<bool(const CurveView&, int)>& pred) {
    QSet<QString> names = target_curve_set();
    if (names.isEmpty()) return;
    QJsonArray keys;
    for (const CurveView& c : canvas_->curves()) {
        if (!names.contains(c.curve) || c.locked) continue;
        for (int ki = 0; ki < c.keys.size(); ++ki)
            if (pred(c, ki)) keys.append(QJsonArray{c.curve, ki});
    }
    if (keys.isEmpty()) return;
    exec("editKeys", QJsonObject{{"keys", keys}, {"delete", true}});
    refresh();
}

void GraphEditor::add_inbetween(int dir) {
    QJsonArray cs = target_curves();
    if (cs.isEmpty()) return;
    double now = canvas_->time();
    QJsonArray keys;
    QVector<QPair<QString, double>> moved;
    for (auto& k : canvas_->selected_times()) {
        moved.append({k.first, k.second >= now - 1e-6 ? k.second + dir : k.second});
        keys.append(QJsonArray{k.first, k.second});
    }
    QString range = QString("%1:100000000").arg(now);
    QJsonObject call{{"args", cs}, {"edit", true}, {"time", range}, {"relative", true}, {"timeChange", double(dir)}, {"option", "over"}, {"animation", "objects"}};
    if (!moved.isEmpty()) canvas_->begin_pending_selection(moved);
    exec("keyframe", call);
    refresh();
    if (!moved.isEmpty()) canvas_->end_pending_selection();
}

void GraphEditor::refresh() {
    if (!canvas_ || !panel_) return;
    // The visible frames (and a margin), sampled a few pixels apart. Use full precision for tight views.
    auto [lo, hi, step] = canvas_->sample_window();
    QString range = QString("%1:%2:%3").arg(QString::number(lo, 'g', 17), QString::number(hi, 'g', 17), QString::number(step, 'g', 17));
    if (!show_layer_weight_) range += ":hideLayerWeight";
    QJsonObject r;
    const QJsonArray traxSelection = query("traxSelection").toArray();
    const bool clipMode = !traxSelection.isEmpty();
    QString clipKey;
    for (const QJsonValue& v : traxSelection) {
        const QJsonObject o = v.toObject();
        clipKey += o["character"].toString() + "|" + o["clip"].toString() + "|" + o["source"].toString() + ";";
    }
    if (clipMode) {
        // Clip curves are a view of their own: leave the manual/auto scene object list alone.
        r = query("animCurves", range).toObject();
    } else if (!auto_load_) {
        if (load_armed_) {
            QJsonObject selR = query("animCurves", range).toObject();
            QStringList qnodes;
            for (const QJsonValue& ov : selR["objects"].toArray()) {
                const QString node = ov.toObject()["node"].toString();
                if (!qnodes.contains(node)) qnodes << node;
            }
            if (merge_load_) {
                for (const QString& n : qnodes)
                    if (!loaded_nodes_.contains(n)) loaded_nodes_ << n;
            } else {
                loaded_nodes_ = qnodes;
            }
            load_armed_ = false;
            merge_load_ = false;
        }
        if (!loaded_nodes_.isEmpty()) {
            r = query("animCurves", range + ";nodes=" + loaded_nodes_.join(',')).toObject();
        } else {
            // Keep the playhead/time current even with nothing loaded, but show no objects.
            QJsonObject tmp = query("animCurves", range).toObject();
            r = QJsonObject{{"time", tmp["time"]}, {"objects", QJsonArray()}};
        }
    } else if (bookmark_override_ && !override_nodes_.isEmpty()) {
        // A bookmark keeps its object in view until the scene selection changes.
        const QStringList nowSelection = scene_selection_names();
        if (nowSelection == last_scene_selection_) {
            r = query("animCurves", range + ";nodes=" + override_nodes_.join(',')).toObject();
        } else {
            bookmark_override_ = false;
            override_nodes_.clear();
            last_scene_selection_ = nowSelection;
            r = query("animCurves", range).toObject();
            loaded_nodes_.clear();
            for (const QJsonValue& ov : r["objects"].toArray()) {
                const QString node = ov.toObject()["node"].toString();
                if (!loaded_nodes_.contains(node)) loaded_nodes_ << node;
            }
        }
    } else {
        r = query("animCurves", range).toObject();
        loaded_nodes_.clear();
        for (const QJsonValue& ov : r["objects"].toArray()) {
            const QString node = ov.toObject()["node"].toString();
            if (!loaded_nodes_.contains(node)) loaded_nodes_ << node;
        }
    }
    QStringList key_list;
    QVector<CurveView> curves = curves_from_json(r, &key_list);

    // One metadata pass per object: type, shapes, and the attribute sets used by the outliner filters.
    struct Meta {
        QString type;
        QStringList shapes, shapeTypes, animatedShapes;
        QSet<QString> keyableAttrs, visibleAttrs, userDefinedAttrs;
    };
    QHash<QString, Meta> meta;
    for (const CurveView& cv : curves) {
        if (meta.contains(cv.node)) continue;
        Meta m;
        m.type = ask("nodeType", QJsonObject{{"args", QJsonArray{cv.node}}}).toString();
        if (m.type.isEmpty()) m.type = "transform";
        for (const QJsonValue& sv : ask("listRelatives", QJsonObject{{"args", QJsonArray{cv.node}}, {"shapes", true}, {"fullPath", true}}).toArray()) {
            const QString sp = sv.toString();
            m.shapes << sp;
            const QString st = ask("nodeType", QJsonObject{{"args", QJsonArray{sp}}}).toString();
            m.shapeTypes << (st.isEmpty() ? QString("mesh") : st);
            QJsonArray anim = ask("listConnections", QJsonObject{{"args", QJsonArray{sp}}, {"source", true}, {"destination", false}, {"type", "animCurve"}}).toArray();
            if (!anim.isEmpty()) m.animatedShapes << sp;
        }
        auto listAttrs = [&](const char* flag) {
            QSet<QString> out;
            QJsonObject call{{"args", QJsonArray{cv.node}}};
            if (flag) call[flag] = true;
            for (const QJsonValue& v : ask("listAttr", call).toArray()) out.insert(v.toString());
            return out;
        };
        m.keyableAttrs = listAttrs("keyable");
        m.visibleAttrs = listAttrs("visible");
        m.userDefinedAttrs = listAttrs("userDefined");
        meta.insert(cv.node, m);
    }
    for (CurveView& cv : curves) {
        const Meta& m = meta[cv.node];
        cv.keyable = m.keyableAttrs.contains(cv.attrName);
        cv.userDefined = m.userDefinedAttrs.contains(cv.attrName);
        cv.hidden = !cv.keyable && !m.visibleAttrs.contains(cv.attrName);
    }
    canvas_->set_curves(curves, r["time"].toDouble(1));

    // The outliner's objects and their animated channels, in the reference's order.
    QVector<GraphObject> objects;
    QHash<QString, int> objIndex;
    for (const CurveView& cv : curves) {
        int oi = objIndex.value(cv.node, -1);
        if (oi < 0) {
            GraphObject o;
            o.path = cv.node;
            o.name = cv.node.section('|', -1);
            const Meta& m = meta[cv.node];
            o.type = m.type;
            o.shapes = m.shapes;
            o.shapeTypes = m.shapeTypes;
            o.animatedShapes = m.animatedShapes;
            o.keyableAttrs = m.keyableAttrs;
            o.visibleAttrs = m.visibleAttrs;
            o.userDefinedAttrs = m.userDefinedAttrs;
            oi = objects.size();
            objIndex.insert(o.path, oi);
            objects.append(o);
        }
        GraphObject& o = objects[oi];
        GraphChannel gc;
        gc.curve = cv.curve;
        gc.label = channel_label(cv.channel);
        gc.plug = cv.plug;
        gc.channel = cv.channel;
        gc.node = cv.node;
        gc.attrName = cv.attrName;
        gc.suffix = cv.channel.mid(base_channel(cv.channel).size()).trimmed();
        gc.curveType = cv.curveType;
        gc.color = cv.color;
        gc.component = cv.component;
        gc.locked = cv.locked;
        gc.muted = cv.muted;
        gc.pinned = pinned_.contains(cv.curve);
        gc.keyable = cv.keyable;
        gc.userDefined = cv.userDefined;
        gc.hidden = cv.hidden;
        gc.drivenKey = cv.drivenKey;
        o.channels.append(gc);
    }
    for (GraphObject& o : objects) {
        std::stable_sort(o.channels.begin(), o.channels.end(), [](const GraphChannel& a, const GraphChannel& b) {
            int ka = channel_order(a.channel), kb = channel_order(b.channel);
            if (ka != kb) return ka < kb;
            return a.label < b.label;
        });
    }
    // Keep only pins that still exist.
    QSet<QString> liveCurves;
    for (const CurveView& c : curves) liveCurves.insert(c.curve);
    pinned_.intersect(liveCurves);
    panel_->set_pinned(pinned_);
    const bool responseClipMode = r["clipMode"].toBool();
    bool initializeClipSelection = false;
    if (responseClipMode && (!in_clip_mode_ || clip_selection_key_ != clipKey)) {
        if (!in_clip_mode_) {
            // Snapshot before set_objects intersects the selection against the clip curves, whose names differ.
            pre_clip_selection_ = panel_->selected_curves();
            in_clip_mode_ = true;
        }
        clip_selection_key_ = clipKey;
        initializeClipSelection = true;
    }
    panel_->set_objects(objects);
    if (responseClipMode) {
        if (initializeClipSelection) {
            QSet<QString> clipCurves;
            for (const CurveView& cv : curves) clipCurves.insert(cv.curve);
            if (!clipCurves.isEmpty() && panel_->selected_curves() != clipCurves) panel_->select_curves(clipCurves);
        }
    } else if (in_clip_mode_) {
        in_clip_mode_ = false;
        clip_selection_key_.clear();
        QSet<QString> restore;
        for (const QString& curve : pre_clip_selection_) {
            if (liveCurves.contains(curve)) restore.insert(curve);
        }
        if (panel_->selected_curves() != restore) panel_->select_curves(restore);
        pre_clip_selection_.clear();
    }
    // Show Animated Shapes controls whether one, all or no animated shapes are listed per object; expand carrying nodes for All/One.
    panel_->set_show_animated_shapes(animated_shapes_);
    if (animated_shapes_ == 2) {
        for (const QString& path : auto_expanded_shapes_) panel_->collapse_children_of(path);
        auto_expanded_shapes_.clear();
    } else {
        QSet<QString> liveObjects;
        for (const GraphObject& o : objects) {
            if (o.animatedShapes.isEmpty()) continue;
            liveObjects.insert(o.path);
            if (!auto_expanded_shapes_.contains(o.path)) {
                panel_->expand_children_of(o.path);
                auto_expanded_shapes_.insert(o.path);
            }
        }
        for (auto it = auto_expanded_shapes_.begin(); it != auto_expanded_shapes_.end();) {
            if (!liveObjects.contains(*it)) {
                panel_->collapse_children_of(*it);
                it = auto_expanded_shapes_.erase(it);
            } else ++it;
        }
    }
    refresh_playback_range();
    update_visibility();
    QSet<QString> keyCurves;
    for (auto& k : canvas_->selected_keys()) keyCurves.insert(k.first);
    panel_->set_selected_key_curves(keyCurves);
    update_toolbar_state();
    update_stats();
    tree_key_ = key_list.join(",");
}

} // namespace az

#include "grapheditor.moc"
