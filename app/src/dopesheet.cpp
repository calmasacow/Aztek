#include "dopesheet.h"
#include "aztek.h"
#include "host.h"
#include "icons.h"
#include "themes.h"

#include <QAction>
#include <QActionGroup>
#include <QApplication>
#include <QCheckBox>
#include <QComboBox>
#include <QContextMenuEvent>
#include <QDialog>
#include <QDialogButtonBox>
#include <QDoubleSpinBox>
#include <QFile>
#include <QFileDialog>
#include <QFormLayout>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QHelpEvent>
#include <QInputDialog>
#include <QJsonDocument>
#include <QKeyEvent>
#include <QLabel>
#include <QListWidget>
#include <QLineEdit>
#include <QMenu>
#include <QMenuBar>
#include <QMessageBox>
#include <QMouseEvent>
#include <QPainter>
#include <QDesktopServices>
#include <QStandardPaths>
#include <QPainterPath>
#include <QPointer>
#include <QPolygonF>
#include <QResizeEvent>
#include <QSignalBlocker>
#include <QSpinBox>
#include <QTimer>
#include <QToolBar>
#include <QToolButton>
#include <QToolTip>
#include <QVBoxLayout>
#include <QWheelEvent>
#include <algorithm>
#include <charconv>
#include <cmath>
#include <functional>

namespace az {

namespace {

const QColor kPanelBg(29, 29, 29);
const QColor kPanelBorder(68, 68, 68);
const QColor kSummaryColor(218, 145, 109);
const QColor kObjectColor(193, 162, 224);
const QColor kRulerBg(43, 43, 43);
const QColor kCanvasBg(41, 41, 41);
const QColor kGridLine(43, 43, 43);
const QColor kSummaryRowBg(52, 43, 39);
const QColor kSummaryCanvasBg(64, 55, 51);
const QColor kObjectRowBg(49, 45, 52);
const QColor kObjectCanvasBg(61, 57, 65);
const QColor kSetRowBg(41, 46, 52);
const QColor kSetCanvasBg(53, 59, 64);
const QColor kActiveRowBg(70, 66, 73);
const QColor kActiveCanvasBg(81, 77, 84);

QColor set_palette(int i);

QColor blend(const QColor& a, const QColor& b, double t) {
    return QColor(int(a.red() + (b.red() - a.red()) * t), int(a.green() + (b.green() - a.green()) * t),
                  int(a.blue() + (b.blue() - a.blue()) * t));
}

// Classic keeps its reference row tints; other themes derive the rows from the active theme and tint them softly
// with the row-kind colour.
QColor dope_base() { return classic_theme() ? kPanelBg : theme_color("base"); }
QColor dope_alt() { return classic_theme() ? kPanelBg : theme_color("alt"); }
QColor dope_chrome() { return classic_theme() ? kRulerBg : theme_color("chrome"); }
QColor dope_border() { return classic_theme() ? kPanelBorder : theme_color("border"); }
QColor dope_hover() { return classic_theme() ? kActiveRowBg : theme_color("hover"); }
QColor dope_grid() { return classic_theme() ? kGridLine : blend(theme_color("base"), theme_color("text"), 0.18); }
QColor dope_summary_row() { return classic_theme() ? kSummaryRowBg : blend(theme_color("base"), kSummaryColor, 0.16); }
QColor dope_object_row() { return classic_theme() ? kObjectRowBg : blend(theme_color("base"), kObjectColor, 0.14); }
QColor dope_set_row() { return classic_theme() ? kSetRowBg : blend(theme_color("base"), set_palette(0), 0.14); }
QColor dope_summary_canvas() { return classic_theme() ? kSummaryCanvasBg : blend(theme_color("base"), kSummaryColor, 0.22); }
QColor dope_object_canvas() { return classic_theme() ? kObjectCanvasBg : blend(theme_color("base"), kObjectColor, 0.20); }
QColor dope_set_canvas() { return classic_theme() ? kSetCanvasBg : blend(theme_color("base"), set_palette(0), 0.20); }
QColor dope_contrasting_text(const QColor& bg) { return bg.lightness() > 128 ? QColor(24, 24, 24) : QColor(244, 244, 244); }

QJsonArray plugs_of_curve(const QString& curve) {
    return ask("listConnections", QJsonObject{{"args", QJsonArray{curve}}, {"plugs", true}, {"destination", true}, {"source", false}}).toArray();
}

bool is_clip_curve(const QString& curve) { return curve.startsWith("clip:"); }

bool refs_are_clip(const QJsonArray& refs) {
    for (const QJsonValue& v : refs) {
        const QJsonArray pair = v.toArray();
        if (!pair.isEmpty() && pair.at(0).isString() && is_clip_curve(pair.at(0).toString())) return true;
    }
    return false;
}

QString shape_name(const QString& path) { return path.section('|', -1); }

QString format_number(double v) {
    if (std::abs(v - std::round(v)) < 1e-6) return QString::number(qRound64(v));
    return QString::number(v, 'g', 6);
}

QColor set_palette(int i) {
    static const QList<QColor> colors{QColor(126, 172, 218), QColor(116, 191, 150), QColor(220, 156, 111),
                                      QColor(190, 154, 220), QColor(214, 190, 112), QColor(103, 189, 197)};
    return colors.at(i % colors.size());
}

bool object_kind_matches(const DopeObjectData& o, const QString& kind) {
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

bool channel_kind_matches(const DopeObjectData& o, const DopeCurveData& c, const QString& kind) {
    const QString& base = c.attrName;
    const bool keyable = o.keyableAttrs.contains(base);
    const bool userDefined = o.userDefinedAttrs.contains(base);
    const bool hidden = !keyable && !o.visibleAttrs.contains(base);
    const bool driven = c.curveType.startsWith("animCurveU");
    if (kind == "keyable") return keyable;
    if (kind == "scale") return base.startsWith("scale");
    if (kind == "rotate") return base.startsWith("rotate");
    if (kind == "translate") return base.startsWith("translate");
    if (kind == "srt") return base.startsWith("scale") || base.startsWith("rotate") || base.startsWith("translate");
    if (kind == "hidden") return hidden;
    if (kind == "animCurve") return !driven;
    if (kind == "drivenKey") return driven;
    if (kind == "expression" || kind == "published") return false;
    if (kind == "userDefined") return userDefined;
    return false;
}

bool is_section_header_kind(DopeRow::Kind k) {
    return k == DopeRow::Kind::Summary || k == DopeRow::Kind::ChannelSetsHeader ||
           k == DopeRow::Kind::ObjectSelectionHeader;
}

struct RowSection {
    int header = -1;
    int first = -1;
    int last = -1;
    bool valid = false;
};

RowSection row_section(const QVector<DopeRow>& rows, int row) {
    if (row < 0 || row >= rows.size()) return {};
    // The scene summary is an independent selectable row, not one of the collapsible section headers.
    if (rows[row].kind == DopeRow::Kind::SceneSummary) return {row, row, row, true};
    int header = -1;
    for (int i = row; i >= 0; --i)
        if (is_section_header_kind(rows[i].kind)) { header = i; break; }
    if (header < 0) return {};
    int last = rows.size() - 1;
    for (int i = header + 1; i < rows.size(); ++i)
        if (is_section_header_kind(rows[i].kind)) { last = i - 1; break; }
    return {header, header + 1, last, header + 1 <= last};
}

} // namespace

// ---------------------------------------------------------------------------------------------------------------------
// Menus

class DopeAction : public QAction {
public:
    using QAction::QAction;
    std::function<void()> option_fn;
};

class DopeMenu : public QMenu {
public:
    explicit DopeMenu(const QString& title, QWidget* parent = nullptr) : QMenu(title, parent) { setToolTipsVisible(true); }
    explicit DopeMenu(QWidget* parent = nullptr) : QMenu(parent) { setToolTipsVisible(true); }
protected:
    static QRectF option_box(QAction* a, const QRect& r) {
        return QRectF(r.right() - 22, r.center().y() - 5.0, 11, 11);
    }
    void paintEvent(QPaintEvent* e) override {
        QMenu::paintEvent(e);
        QPainter p(this);
        for (QAction* a : actions()) {
            if (!a->property("optionBox").toBool() || !a->isVisible()) continue;
            QRect r = actionGeometry(a);
            if (!r.isValid() || r.isEmpty()) continue;
            QColor c = a->isEnabled() ? palette().color(QPalette::Text) : palette().color(QPalette::Disabled, QPalette::Text);
            QRectF box = option_box(a, r);
            p.setPen(QPen(c, 1.1));
            p.setBrush(palette().color(QPalette::Window).lighter(112));
            p.drawRect(box.adjusted(1, 1, -1, -1));
        }
    }
    void mousePressEvent(QMouseEvent* e) override {
        if (e->button() == Qt::LeftButton) {
            QAction* a = actionAt(e->position().toPoint());
            if (a && a->isEnabled() && a->property("optionBox").toBool() && option_box(a, actionGeometry(a)).contains(e->position())) {
                option_target_ = a;
                e->accept();
                return;
            }
        }
        QMenu::mousePressEvent(e);
    }
    void mouseReleaseEvent(QMouseEvent* e) override {
        if (option_target_) {
            QAction* a = option_target_;
            option_target_ = nullptr;
            if (option_box(a, actionGeometry(a)).adjusted(-3, -3, 3, 3).contains(e->position())) {
                close();
                auto* da = dynamic_cast<DopeAction*>(a);
                if (da && da->option_fn) da->option_fn();
                else a->trigger();
            }
            e->accept();
            return;
        }
        QMenu::mouseReleaseEvent(e);
    }
private:
    QAction* option_target_ = nullptr;
};

static DopeMenu* sub_menu(QMenu* parent, const QString& title) {
    auto* m = new DopeMenu(title, parent);
    parent->addMenu(m);
    return m;
}

static QAction* plain_action(QMenu* m, const QString& text, std::function<void()> fn, const QString& tip = {}) {
    QAction* a = m->addAction(text);
    if (!tip.isEmpty()) { a->setToolTip(tip); a->setStatusTip(tip); }
    if (fn) QObject::connect(a, &QAction::triggered, m, [fn = std::move(fn)] { fn(); });
    return a;
}

static QAction* opt_action(QMenu* m, const QString& text, std::function<void()> fn, const QString& tip = {}, std::function<void()> option_fn = {}) {
    auto* a = new DopeAction(text, m);
    m->addAction(a);
    a->setProperty("optionBox", true);
    a->option_fn = option_fn ? std::move(option_fn) : fn;
    if (!tip.isEmpty()) { a->setToolTip(tip); a->setStatusTip(tip); }
    if (fn) QObject::connect(a, &QAction::triggered, m, [fn = std::move(fn)] { fn(); });
    return a;
}

static QAction* check_action(QMenu* m, const QString& text, bool checked, std::function<void(bool)> fn, const QString& tip = {}) {
    QAction* a = m->addAction(text);
    a->setCheckable(true);
    a->setChecked(checked);
    if (!tip.isEmpty()) { a->setToolTip(tip); a->setStatusTip(tip); }
    QObject::connect(a, &QAction::toggled, m, [fn = std::move(fn)](bool on) { if (fn) fn(on); });
    return a;
}

static QAction* unavailable_action(QMenu* m, const QString& text, bool option_box = false, bool checkable = false, bool checked = false) {
    QAction* a = m->addAction(text);
    a->setEnabled(false);
    a->setToolTip("Not implemented yet");
    a->setStatusTip("Not implemented yet");
    if (option_box) a->setProperty("optionBox", true);
    if (checkable) {
        a->setCheckable(true);
        a->setChecked(checked);
    }
    return a;
}

// ---------------------------------------------------------------------------------------------------------------------
// Left outliner

DopeOutliner::DopeOutliner(QWidget* parent) : QWidget(parent) {
    setObjectName("dopeOutliner");
    setMouseTracking(true);
    setFocusPolicy(Qt::ClickFocus);
    setMinimumWidth(120);
    drag_timer_ = new QTimer(this);
    drag_timer_->setInterval(60);
    connect(drag_timer_, &QTimer::timeout, this, [this] { update_drag_target(); });
}

void DopeOutliner::set_rows(const QVector<DopeRow>& rows) {
    rows_ = rows;
    scroll_ = qBound(0, scroll_, qMax(0, contentHeight() - (height() - 25)));
    if (hover_row_ >= rows_.size()) hover_row_ = -1;
    if (edit_) {
        int found = -1;
        for (int i = 0; i < rows_.size(); ++i)
            if (rows_[i].kind == DopeRow::Kind::ChannelSetRow && rows_[i].path == edit_id_) { found = i; break; }
        if (found < 0) {
            edit_->hide();
        } else {
            QRectF r = row_rect(found);
            edit_->setGeometry(int(r.left()) + 43, int(r.top()) + 3, qMax(30, width() - 53), 19);
            edit_->raise();
        }
    }
    update();
}

void DopeOutliner::set_selected_rows(const QSet<QString>& keys) {
    if (selected_ == keys) return;
    selected_ = keys;
    update();
}

void DopeOutliner::set_active_curves(const QSet<QString>& curves) {
    if (active_curves_ == curves) return;
    active_curves_ = curves;
    update();
}

void DopeOutliner::set_show_mute_info(bool on) {
    if (show_mute_info_ == on) return;
    show_mute_info_ = on;
    update();
}

void DopeOutliner::set_hover_row(int row) {
    if (row >= rows_.size()) row = -1;
    if (hover_row_ == row) return;
    hover_row_ = row;
    update();
}

void DopeOutliner::set_scroll(int y) {
    int maxScroll = qMax(0, contentHeight() - (height() - 25));
    y = qBound(0, y, maxScroll);
    if (scroll_ == y) return;
    scroll_ = y;
    update();
}

int DopeOutliner::contentHeight() const { return int(rows_.size()) * 25; }

QRectF DopeOutliner::row_rect(int row) const {
    return QRectF(0, 25 + row * 25 - scroll_, width(), 25);
}

int DopeOutliner::row_at(int y) const {
    if (y < 25) return -1;
    int idx = (y - 25 + scroll_) / 25;
    if (idx < 0 || idx >= rows_.size()) return -1;
    return idx;
}

DopePart DopeOutliner::part_at(int row, const QPoint& pos, DopeRow* out) const {
    if (row < 0 || row >= rows_.size()) return DopePart::None;
    const DopeRow& r = rows_[row];
    if (out) *out = r;
    int cy = 25 + row * 25 - scroll_ + 12;
    int x = pos.x();
    auto nearY = [&] { return std::abs(pos.y() - cy) <= 10; };
    if (r.kind == DopeRow::Kind::ChannelSetsHeader) {
        if (x >= width() - 38 && x <= width() - 4 && nearY()) return DopePart::Plus;
        if (x < 150 && nearY()) return DopePart::HeaderToggle;
        return DopePart::Body;
    }
    if (r.kind == DopeRow::Kind::ObjectSelectionHeader) {
        if (x < 150 && nearY()) return DopePart::HeaderToggle;
        return DopePart::Body;
    }
    if (r.kind == DopeRow::Kind::Summary) {
        if (x >= 26 && x <= 48 && nearY()) return DopePart::SummaryToggle;
        return DopePart::Body;
    }
    if (r.kind == DopeRow::Kind::SceneSummary) return DopePart::Body;
    if (r.kind == DopeRow::Kind::ChannelSetRow) {
        if (x >= 24 && x <= 44 && nearY()) return DopePart::HeaderToggle;
        return DopePart::Body;
    }
    if (r.kind == DopeRow::Kind::SummaryGroup) {
        if (r.hasAttrs && x >= qMax(4, r.textX - 26) && x <= r.textX + 2 && nearY()) return DopePart::HeaderToggle;
        return DopePart::Body;
    }
    if (r.kind == DopeRow::Kind::ObjectRow) {
        if (x >= 19 && x <= 35 && nearY()) return DopePart::AttrToggle;
        if (x >= 37 && x <= 53 && nearY()) return DopePart::ShapeToggle;
        if (x >= width() - 50 && x < width() - 26 && nearY()) return DopePart::Lock;
        if (x >= width() - 26 && x <= width() && nearY()) return DopePart::Mute;
        return DopePart::Body;
    }
    if (r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ChannelSetChannel ||
        r.kind == DopeRow::Kind::ChannelSetObject) {
        if (x >= width() - 50 && x < width() - 26 && nearY()) return DopePart::Lock;
        if (x >= width() - 26 && x <= width() && nearY()) return DopePart::Mute;
        return DopePart::Body;
    }
    return DopePart::Body;
}

void DopeOutliner::edit_set_name(const QString& id) {
    if (!edit_) {
        edit_ = new QLineEdit(this);
        edit_->setObjectName("dopeSetEdit");
        edit_->installEventFilter(this);
        connect(edit_, &QLineEdit::editingFinished, this, [this] {
            if (!edit_ || edit_id_.isEmpty()) return;
            if (edit_cancel_) { edit_cancel_ = false; return; }
            const QString id = edit_id_;
            const QString name = edit_->text().trimmed();
            edit_id_.clear();
            edit_->hide();
            emit setRenamed(id, name);
        });
    }
    edit_cancel_ = false;
    edit_id_ = id;
    for (int i = 0; i < rows_.size(); ++i) {
        if (rows_[i].kind == DopeRow::Kind::ChannelSetRow && rows_[i].path == id) {
            QRectF rr = row_rect(i);
            edit_->setText(rows_[i].label);
            edit_->selectAll();
            edit_->setGeometry(int(rr.left()) + 43, int(rr.top()) + 3, qMax(30, width() - 53), 19);
            edit_->show();
            edit_->raise();
            edit_->setFocus();
            return;
        }
    }
}

void DopeOutliner::paintEvent(QPaintEvent*) {
    QPainter p(this);
    p.setRenderHint(QPainter::Antialiasing, true);
    const bool classic = classic_theme();
    const QColor panelBg = dope_base(), panelBorder = dope_border(), summaryRow = dope_summary_row(),
                 objectRow = dope_object_row(), setRow = dope_set_row(), activeRow = dope_hover(),
                 selBg = classic ? QColor(255, 255, 255) : palette().color(QPalette::Highlight),
                 selFg = classic ? QColor(26, 26, 26) : palette().color(QPalette::HighlightedText),
                 fgNormal = classic ? QColor(228, 230, 234) : palette().color(QPalette::WindowText),
                 dimInk = classic ? QColor(170, 170, 174) : theme_color("dim"),
                 iconInk = classic ? QColor(142, 146, 152) : theme_color("text"),
                 iconBright = classic ? QColor(225, 225, 228) : theme_color("bright"),
                 borderLine = classic ? QColor(24, 24, 24) : theme_color("border");
    p.fillRect(rect(), panelBg);
    p.fillRect(QRectF(0, 0, 2, height()), panelBorder);
    QFont base = font();
    base.setPointSizeF(8.6);
    QFont italic = base;
    italic.setItalic(true);
    QFont bold = base;
    bold.setBold(true);
    const int cw = width();
    for (int i = 0; i < rows_.size(); ++i) {
        QRectF rr = row_rect(i);
        if (rr.bottom() < 25 || rr.top() > height()) continue;
        const DopeRow& r = rows_[i];
        const bool sel = selected_.contains(r.key);
        const bool hover = i == hover_row_;
        bool active = false;
        if (r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ChannelSetChannel)
            for (const QString& c : r.curves)
                if (active_curves_.contains(c)) { active = true; break; }
        QColor bg = panelBg;
        if (r.kind == DopeRow::Kind::Summary || r.kind == DopeRow::Kind::SceneSummary || r.kind == DopeRow::Kind::SummaryGroup) bg = summaryRow;
        else if (r.kind == DopeRow::Kind::ObjectRow || r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ShapeRow) bg = objectRow;
        else if (r.kind == DopeRow::Kind::ChannelSetRow || r.kind == DopeRow::Kind::ChannelSetObject || r.kind == DopeRow::Kind::ChannelSetChannel) bg = setRow;
        const bool highlight = (active || hover) && (r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ChannelSetChannel ||
                                                     r.kind == DopeRow::Kind::ObjectRow || r.kind == DopeRow::Kind::ChannelSetObject ||
                                                     r.kind == DopeRow::Kind::Summary || r.kind == DopeRow::Kind::SceneSummary ||
                                                     r.kind == DopeRow::Kind::SummaryGroup);
        if (sel) {
            p.fillRect(QRectF(20, rr.top(), cw - 20, 24), selBg);
        } else if (highlight) {
            const bool summaryStyle = r.kind == DopeRow::Kind::Summary || r.kind == DopeRow::Kind::SceneSummary || r.kind == DopeRow::Kind::SummaryGroup;
            p.fillRect(QRectF(4, rr.top(), cw - 4, 24), classic ? (summaryStyle ? QColor(63, 53, 48)
                                                                                  : (r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ChannelSetChannel ? kActiveRowBg : bg.lighter(115)))
                                                               : blend(activeRow, bg, 0.25));
        } else {
            p.fillRect(QRectF(4, rr.top(), cw - 4, 24), bg);
        }
        // Colour strip at the left.
        if (r.kind != DopeRow::Kind::ChannelSetsHeader && r.kind != DopeRow::Kind::ObjectSelectionHeader) {
            p.fillRect(QRectF(12, rr.top(), 8, 24), r.color);
        }
        // Section triangles and the add-set plus.
        auto draw_tri = [&](double x, double cy, bool down) {
            QPolygonF t;
            if (down) t << QPointF(x - 4, cy - 2.5) << QPointF(x + 4, cy - 2.5) << QPointF(x, cy + 3);
            else t << QPointF(x - 2.5, cy - 4) << QPointF(x + 3.5, cy) << QPointF(x - 2.5, cy + 4);
            p.setPen(Qt::NoPen);
            p.setBrush(dimInk);
            p.drawPolygon(t);
        };
        const double cy = rr.top() + 12;
        if (r.kind == DopeRow::Kind::Summary) {
            draw_tri(37, cy, r.attrsExpanded);
        } else if (r.kind == DopeRow::Kind::ChannelSetRow) {
            draw_tri(34, cy, r.attrsExpanded);
        } else if (r.kind == DopeRow::Kind::SummaryGroup) {
            if (r.hasAttrs) draw_tri(r.textX - 14, cy, r.attrsExpanded);
        } else if (r.kind == DopeRow::Kind::ChannelSetsHeader) {
            draw_tri(20, cy, r.attrsExpanded);
            p.setPen(QPen(sel ? selFg : fgNormal, 1.6, Qt::SolidLine, Qt::RoundCap));
            double px = cw - 22;
            p.drawLine(QPointF(px - 5, cy), QPointF(px + 5, cy));
            p.drawLine(QPointF(px, cy - 5), QPointF(px, cy + 5));
        } else if (r.kind == DopeRow::Kind::ObjectSelectionHeader) {
            draw_tri(20, cy, r.attrsExpanded);
        } else if (r.kind == DopeRow::Kind::ObjectRow) {
            QColor ic = iconInk;
            // Attribute expand/collapse: circle with minus/plus.
            p.setPen(QPen(ic, 1.25));
            p.setBrush(Qt::NoBrush);
            p.drawEllipse(QPointF(27, cy), 5.2, 5.2);
            p.drawLine(QPointF(24.5, cy), QPointF(29.5, cy));
            if (!r.attrsExpanded) p.drawLine(QPointF(27, cy - 2.5), QPointF(27, cy + 2.5));
            // Shape expand/collapse: square with plus/minus.
            p.setPen(QPen(ic, 1.15));
            p.setBrush(classic ? QColor(78, 80, 86) : dope_alt());
            p.drawRect(QRectF(39.5, cy - 4.5, 9, 9));
            p.setPen(QPen(iconBright, 1.15));
            p.drawLine(QPointF(41, cy), QPointF(47, cy));
            if (!r.shapesExpanded) p.drawLine(QPointF(44, cy - 3), QPointF(44, cy + 3));
            // Transform glyph: four small diamonds around a dark centre.
            p.setPen(Qt::NoPen);
            p.setBrush(fgNormal);
            for (const QPointF& o : {QPointF(0, -3.0), QPointF(0, 3.0), QPointF(-3.0, 0), QPointF(3.0, 0)}) {
                QPolygonF d;
                d << QPointF(62 + o.x(), cy + o.y() - 2.3) << QPointF(62 + o.x() + 2.3, cy + o.y())
                  << QPointF(62 + o.x(), cy + o.y() + 2.3) << QPointF(62 + o.x() - 2.3, cy + o.y());
                p.drawPolygon(d);
            }
            p.setBrush(bg.darker(150));
            p.drawEllipse(QPointF(62, cy), 1.5, 1.5);
        }
        // Text.
        const bool dark_text = sel || (r.kind == DopeRow::Kind::ChannelSetsHeader && sel);
        if (r.kind == DopeRow::Kind::SummaryGroup && r.italic) p.setFont(italic);
        else if (r.kind == DopeRow::Kind::Summary || r.kind == DopeRow::Kind::SceneSummary ||
            r.kind == DopeRow::Kind::SummaryGroup || r.kind == DopeRow::Kind::ChannelSetsHeader ||
            r.kind == DopeRow::Kind::ObjectSelectionHeader) p.setFont(bold);
        else if (r.italic) p.setFont(italic);
        else p.setFont(base);
        QColor fg = dark_text ? selFg : fgNormal;
        if (r.kind == DopeRow::Kind::ChannelSetObject || r.kind == DopeRow::Kind::ChannelSetChannel)
            fg = dark_text ? selFg : (classic ? QColor(214, 227, 237) : palette().color(QPalette::WindowText));
        p.setPen(fg);
        int tx = r.textX > 0 ? r.textX : 105;
        if (r.kind == DopeRow::Kind::ChannelSetsHeader) tx = 34;
        else if (r.kind == DopeRow::Kind::ObjectSelectionHeader) tx = 33;
        else if (r.kind == DopeRow::Kind::Summary || r.kind == DopeRow::Kind::SceneSummary) tx = 50;
        else if (r.kind == DopeRow::Kind::ObjectRow) tx = 75;
        else if (r.kind == DopeRow::Kind::ChannelSetRow) tx = 49;
        else if (r.kind == DopeRow::Kind::ChannelSetObject) tx = 68;
        else if (r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ChannelSetChannel || r.kind == DopeRow::Kind::ShapeRow) tx = r.kind == DopeRow::Kind::ShapeRow ? 105 : 105;
        QRectF tr(tx, rr.top(), qMax(10, cw - tx - 8), 24);
        QString text = p.fontMetrics().elidedText(r.label, Qt::ElideRight, int(tr.width()));
        p.drawText(tr, Qt::AlignVCenter | Qt::AlignLeft, text);
        // Selected-key marker before channel names.
        if ((r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ChannelSetChannel) && active) {
            p.setPen(Qt::NoPen);
            p.setBrush(sel ? selFg : (classic ? QColor(235, 235, 238) : theme_color("bright")));
            p.drawRect(QRectF(90, cy - 2.5, 5, 5));
        }
        // Per-row lock / mute icons.
        const bool show_icons = r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ChannelSetChannel ||
                                r.kind == DopeRow::Kind::ObjectRow || r.kind == DopeRow::Kind::ChannelSetObject;
        if (show_icons && (show_mute_info_ || r.locked || r.muted || hover || active || sel)) {
            QColor ic = sel ? (classic ? QColor(105, 108, 114) : selFg)
                            : (r.locked || r.muted ? (classic ? QColor(228, 228, 232) : theme_color("bright"))
                                                   : (classic ? QColor(196, 198, 204) : theme_color("text")));
            const double lx = cw - 40, mx = cw - 17;
            p.setPen(QPen(ic, 1.15));
            p.setBrush(Qt::NoBrush);
            p.drawArc(QRectF(lx - 3.5, cy - 6, 7, 8), 0, 180 * 16);
            p.setBrush(ic);
            p.drawRoundedRect(QRectF(lx - 4.1, cy - 2.2, 8.2, 6.4), 1.0, 1.0);
            p.setPen(QPen(ic, 1.25));
            p.setBrush(Qt::NoBrush);
            p.drawEllipse(QPointF(mx, cy), 5.2, 5.2);
            p.drawLine(QPointF(mx - 3.6, cy + 3.6), QPointF(mx + 3.6, cy - 3.6));
        }
        // Row bottom line.
        if (!sel) {
            p.setPen(borderLine);
            p.drawLine(QPointF(4, rr.top() + 24), QPointF(cw, rr.top() + 24));
        }
    }
}

int DopeOutliner::section_start(int row) const {
    for (int i = qMin(row, rows_.size() - 1); i >= 0; --i)
        if (is_section_header_kind(rows_[i].kind)) return i;
    return -1;
}

int DopeOutliner::section_end(int header) const {
    for (int i = header + 1; i < rows_.size(); ++i)
        if (is_section_header_kind(rows_[i].kind)) return i - 1;
    return rows_.size() - 1;
}

int DopeOutliner::clamp_drag_row(int raw_row, double y) const {
    const int header = section_start(drag_origin_);
    if (header < 0) return drag_origin_;
    const int first = header + 1;
    const int last = section_end(header);
    if (first > last) return drag_origin_;
    if (raw_row < 0) return y < row_rect(drag_origin_).top() ? first : last;
    if (raw_row <= header) return first;
    if (raw_row > last) return last;
    if (is_section_header_kind(rows_[raw_row].kind)) return raw_row < drag_origin_ ? first : last;
    return raw_row;
}

void DopeOutliner::update_drag_target() {
    if (!dragging_) {
        if (drag_timer_) drag_timer_->stop();
        drag_dir_ = 0;
        return;
    }
    const int maxScroll = qMax(0, contentHeight() - (height() - 25));
    if (drag_dir_ != 0 && maxScroll > 0) {
        const int next = qBound(0, scroll_ + drag_dir_ * 25, maxScroll);
        if (next != scroll_) {
            scroll_ = next;
            emit scrollChanged(scroll_);
            update();
        }
    }
    const int r = row_at(int(drag_y_));
    if (r != hover_row_) {
        hover_row_ = r;
        update();
    }
    const int target = clamp_drag_row(r, drag_y_);
    if (target >= 0 && target != drag_current_) {
        drag_current_ = target;
        emit rowsDragged(drag_origin_, drag_current_, drag_mods_);
    }
}

void DopeOutliner::mousePressEvent(QMouseEvent* e) {
    if (e->button() != Qt::LeftButton) return;
    dragging_ = false;
    drag_dir_ = 0;
    if (drag_timer_) drag_timer_->stop();
    setFocus();
    int r = row_at(int(e->position().y()));
    if (r < 0) {
        emit emptyClicked();
        return;
    }
    DopeRow row;
    DopePart part = part_at(r, e->position().toPoint(), &row);
    emit rowClicked(r, e->modifiers(), part);
    if (part == DopePart::Body && !is_section_header_kind(row.kind)) {
        dragging_ = true;
        drag_origin_ = r;
        drag_current_ = r;
        drag_mods_ = e->modifiers();
        drag_y_ = e->position().y();
    }
}

void DopeOutliner::mouseMoveEvent(QMouseEvent* e) {
    if (dragging_ && (e->buttons() & Qt::LeftButton)) {
        drag_y_ = e->position().y();
        int dir = 0;
        if (drag_y_ < 27) dir = -1;
        else if (drag_y_ > height() - 8) dir = 1;
        if (dir != drag_dir_) {
            drag_dir_ = dir;
            if (drag_dir_ != 0 && drag_timer_ && !drag_timer_->isActive()) drag_timer_->start();
            else if (drag_dir_ == 0 && drag_timer_) drag_timer_->stop();
        }
        update_drag_target();
        return;
    }
    int r = row_at(int(e->position().y()));
    if (r != hover_row_) {
        hover_row_ = r;
        update();
    }
}

void DopeOutliner::mouseReleaseEvent(QMouseEvent*) {
    dragging_ = false;
    drag_origin_ = -1;
    drag_current_ = -1;
    drag_dir_ = 0;
    if (drag_timer_) drag_timer_->stop();
}

void DopeOutliner::mouseDoubleClickEvent(QMouseEvent* e) {
    if (e->button() != Qt::LeftButton) return;
    int r = row_at(int(e->position().y()));
    if (r < 0 || r >= rows_.size()) return;
    if (rows_[r].kind == DopeRow::Kind::ChannelSetRow) emit setRenameRequested(rows_[r].path);
}

void DopeOutliner::wheelEvent(QWheelEvent* e) {
    drag_dir_ = 0;
    if (drag_timer_) drag_timer_->stop();
    int maxScroll = qMax(0, contentHeight() - (height() - 25));
    if (maxScroll <= 0) return;
    int next = qBound(0, scroll_ - int(e->angleDelta().y() / 120.0 * 25 * 3), maxScroll);
    if (next != scroll_) {
        scroll_ = next;
        emit scrollChanged(scroll_);
        update();
    }
    e->accept();
}

void DopeOutliner::contextMenuEvent(QContextMenuEvent* e) {
    int r = row_at(e->y());
    emit rowContextMenu(r, e->globalPos());
    e->accept();
}

bool DopeOutliner::event(QEvent* ev) {
    if (ev->type() == QEvent::ToolTip) {
        auto* he = static_cast<QHelpEvent*>(ev);
        int r = row_at(he->y());
        if (r >= 0) {
            DopeRow row;
            DopePart part = part_at(r, he->pos(), &row);
            QString tip;
            if (part == DopePart::Plus) tip = "Create a channel set";
            else if (part == DopePart::Lock) tip = row.locked ? "Unlock Channel" : "Lock Channel";
            else if (part == DopePart::Mute) tip = row.muted ? "Unmute Channel" : "Mute Channel";
            else if (part == DopePart::AttrToggle) tip = "Show or hide the object's animated attributes";
            else if (part == DopePart::ShapeToggle) tip = "Show or hide the object's shape nodes";
            else if (!row.label.isEmpty()) tip = row.label;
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

void DopeOutliner::leaveEvent(QEvent*) {
    drag_dir_ = 0;
    if (drag_timer_) drag_timer_->stop();
    if (hover_row_ != -1) {
        hover_row_ = -1;
        update();
    }
}

bool DopeOutliner::eventFilter(QObject* watched, QEvent* ev) {
    if (watched == edit_ && ev->type() == QEvent::KeyPress) {
        auto* ke = static_cast<QKeyEvent*>(ev);
        if (ke->key() == Qt::Key_Escape) {
            edit_cancel_ = true;
            edit_id_.clear();
            edit_->hide();
            return true;
        }
    }
    return QWidget::eventFilter(watched, ev);
}

// ---------------------------------------------------------------------------------------------------------------------
// Canvas

static QString g_dope_tool = "select";

void DopeCanvas::set_tool(const QString& t) { g_dope_tool = t; }
QString DopeCanvas::tool() { return g_dope_tool; }

DopeCanvas::DopeCanvas(QWidget* parent) : QWidget(parent) {
    setObjectName("dopeCanvas");
    setFocusPolicy(Qt::StrongFocus);
    setMouseTracking(true);
    setMinimumWidth(200);
}

void DopeCanvas::set_data(const QVector<DopeRow>& rows, const QHash<QString, QVector<DopeKey>>& keys, double time) {
    rows_ = rows;
    keys_ = keys;
    time_ = time;
    QSet<QString> shown;
    for (const DopeRow& r : rows_)
        if (r.data) for (const QString& c : r.curves) shown.insert(c);
    // Drop selections on keys that no longer exist or are hidden by the filters.
    for (auto it = sel_.begin(); it != sel_.end();) {
        if (!shown.contains(it->first)) { it = sel_.erase(it); continue; }
        const auto& v = keys_.value(it->first);
        bool ok = false;
        for (const DopeKey& k : v)
            if (std::abs(k.t - it->second) < 1e-6) { ok = true; break; }
        if (!ok) it = sel_.erase(it);
        else ++it;
    }
    if (key_edit_ && key_edit_->isVisible()) reposition_key_edit();
    update();
}

void DopeCanvas::set_locked_curves(const QSet<QString>& curves) {
    locked_curves_ = curves;
}

void DopeCanvas::set_selected_keys(const QSet<QPair<QString, double>>& keys, bool emit_signal) {
    if (sel_ == keys) return;
    sel_ = keys;
    update();
    if (emit_signal) emit selectionChanged();
}

void DopeCanvas::set_selected_rows(const QSet<QString>& rows) {
    if (selected_rows_ == rows) return;
    selected_rows_ = rows;
    update();
}

void DopeCanvas::set_scroll(int y) {
    y = qMax(0, y);
    if (scroll_ == y) return;
    scroll_ = y;
    update();
}

void DopeCanvas::set_show_key_values(bool on) {
    if (show_key_values_ == on) return;
    show_key_values_ = on;
    update();
}

void DopeCanvas::set_time_snap(bool on) { time_snap_ = on; }

void DopeCanvas::set_play_range(double lo, double hi) { play_min_ = lo; play_max_ = hi; }

void DopeCanvas::frame_all() {
    double lo = 1e300, hi = -1e300;
    for (const DopeRow& r : rows_) {
        if (!r.data) continue;
        for (const QString& c : r.curves)
            for (const DopeKey& k : keys_.value(c)) {
                lo = qMin(lo, k.t);
                hi = qMax(hi, k.t);
            }
    }
    if (lo > hi) return;
    double span = qMax(1.0, hi - lo);
    double margin = span * 0.05;
    lo -= margin;
    hi += margin;
    tpp_ = (hi - lo) / qMax(1, width());
    t0_ = lo;
    framed_ = true;
    update();
}

void DopeCanvas::frame_selection() {
    if (sel_.isEmpty()) { frame_all(); return; }
    double lo = 1e300, hi = -1e300;
    for (const auto& s : sel_) { lo = qMin(lo, s.second); hi = qMax(hi, s.second); }
    double span = qMax(1.0, hi - lo);
    double margin = span * 0.05 + 1.0;
    tpp_ = (span + 2 * margin) / qMax(1, width());
    t0_ = lo - margin;
    framed_ = true;
    update();
}

void DopeCanvas::frame_playback_range() {
    if (!(play_max_ > play_min_)) return;
    double span = play_max_ - play_min_;
    tpp_ = span / qMax(1, width());
    t0_ = play_min_;
    framed_ = true;
    update();
}

void DopeCanvas::center_current_time() {
    t0_ = time_ - width() * 0.5 * tpp_;
    update();
}

void DopeCanvas::select_unsnapped() {
    QSet<QPair<QString, double>> out;
    for (const DopeRow& r : rows_) {
        if (!r.data) continue;
        for (const QString& c : r.curves)
            for (const DopeKey& k : keys_.value(c))
                if (std::abs(k.t - std::round(k.t)) > 1e-6) out.insert({c, k.t});
    }
    sel_ = out;
    update();
    emit selectionChanged();
}

void DopeCanvas::select_all_keys() {
    QSet<QPair<QString, double>> out;
    for (const DopeRow& r : rows_) {
        if (!r.data) continue;
        for (const QString& c : r.curves)
            for (const DopeKey& k : keys_.value(c)) out.insert({c, k.t});
    }
    sel_ = out;
    update();
    emit selectionChanged();
}

void DopeCanvas::clear_selection() {
    if (sel_.isEmpty()) return;
    sel_.clear();
    update();
    emit selectionChanged();
}

QList<QPair<QString, double>> DopeCanvas::selected_times() const {
    QList<QPair<QString, double>> out;
    for (const auto& s : sel_) out.append({s.first, s.second});
    return out;
}

QJsonArray DopeCanvas::selected_refs() const {
    QJsonArray out;
    for (const auto& s : sel_) {
        const auto& v = keys_.value(s.first);
        for (int i = 0; i < v.size(); ++i)
            if (std::abs(v[i].t - s.second) < 1e-6) { out.append(QJsonArray{s.first, i}); break; }
    }
    return out;
}

QJsonArray DopeCanvas::editable_selected_refs() const {
    QJsonArray out;
    for (const auto& s : sel_) {
        if (locked_curves_.contains(s.first)) continue;
        const auto& v = keys_.value(s.first);
        for (int i = 0; i < v.size(); ++i)
            if (std::abs(v[i].t - s.second) < 1e-6) { out.append(QJsonArray{s.first, i}); break; }
    }
    return out;
}

QStringList DopeCanvas::editable_row_curves(int row) const {
    QStringList out;
    if (row < 0 || row >= rows_.size()) return out;
    for (const QString& c : rows_[row].curves)
        if (!locked_curves_.contains(c)) out << c;
    return out;
}

int DopeCanvas::row_at(double y) const {
    if (y < kRulerH) return -1;
    int idx = int(std::floor((y - kRulerH + scroll_) / kRowH));
    if (idx < 0 || idx >= rows_.size()) return -1;
    return idx;
}

DopeCanvas::KeyHit DopeCanvas::key_at(QPointF pos) const {
    KeyHit hit;
    int r = row_at(pos.y());
    if (r < 0 || !rows_[r].data) return hit;
    double kw = qMax(2.0, 1.0 / qMax(1e-9, tpp_) - 1.0);
    double best = 1e9;
    for (const QString& c : rows_[r].curves) {
        for (const DopeKey& k : keys_.value(c)) {
            double x = x_of(k.t);
            if (pos.x() >= x - 2.0 && pos.x() <= x + kw + 2.0) {
                double d = std::abs(pos.x() - (x + kw * 0.5));
                if (d < best) { best = d; hit.row = r; hit.t = k.t; }
            }
        }
    }
    return hit;
}

void DopeCanvas::paintEvent(QPaintEvent*) {
    QPainter p(this);
    p.setRenderHint(QPainter::Antialiasing, true);
    const bool classic = classic_theme();
    const QColor canvasBg = classic ? kCanvasBg : theme_color("base");
    const QColor gridLine = dope_grid();
    const QColor summaryCanvas = classic ? kSummaryCanvasBg : dope_summary_canvas();
    const QColor objectCanvas = classic ? kObjectCanvasBg : dope_object_canvas();
    const QColor setCanvas = classic ? kSetCanvasBg : dope_set_canvas();
    const QColor activeCanvas = classic ? kActiveCanvasBg : theme_color("hover");
    const QColor rulerBg = classic ? kRulerBg : theme_color("chrome");
    const QColor labelInk = classic ? QColor(180, 180, 182) : palette().color(QPalette::WindowText);
    const QColor playheadLine = classic ? QColor(255, 255, 255) : theme_color("hi");
    const QColor playheadFill = classic ? QColor(245, 245, 245) : theme_color("hi");
    const QColor playheadInk = classic ? QColor(35, 35, 35) : palette().color(QPalette::HighlightedText);
    const QColor selBg = classic ? QColor(255, 255, 255) : palette().color(QPalette::Highlight);
    const QColor selInk = classic ? QColor(26, 26, 26) : palette().color(QPalette::HighlightedText);
    p.fillRect(rect(), canvasBg);

    const double step = [&] {
        static const double steps[] = {1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000};
        for (double s : steps)
            if (s / qMax(1e-9, tpp_) >= 70) return s;
        return 10000.0;
    }();
    const double tLeft = t_of(0), tRight = t_of(width());

    // Row fills.
    for (int i = 0; i < rows_.size(); ++i) {
        double y = row_top(i);
        if (y + kRowH < kRulerH || y > height()) continue;
        const DopeRow& r = rows_[i];
        QColor bg = canvasBg;
        if (r.kind == DopeRow::Kind::Summary || r.kind == DopeRow::Kind::SceneSummary || r.kind == DopeRow::Kind::SummaryGroup) bg = summaryCanvas;
        else if (r.kind == DopeRow::Kind::ObjectRow || r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ShapeRow) bg = objectCanvas;
        else if (r.kind == DopeRow::Kind::ChannelSetRow || r.kind == DopeRow::Kind::ChannelSetObject || r.kind == DopeRow::Kind::ChannelSetChannel) bg = setCanvas;
        if (r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ChannelSetChannel) {
            bool active = false;
            for (const QString& c : r.curves)
                for (const auto& s : sel_)
                    if (s.first == c) { active = true; break; }
            if (active || hover_row_ == i || selected_rows_.contains(r.key)) bg = activeCanvas;
        }
        p.fillRect(QRectF(0, y, width(), 24), bg);
        p.setPen(gridLine);
        p.drawLine(QPointF(0, y + 24), QPointF(width(), y + 24));
    }

    // Time grid through canvas rows.
    p.setPen(gridLine);
    double first = std::floor(tLeft / step) * step;
    for (double t = first; t <= tRight + step * 0.5; t += step) {
        double x = x_of(t);
        if (x >= -1 && x <= width() + 1) p.drawLine(QPointF(x, 0), QPointF(x, height()));
    }

    // Row keys.
    struct Agg { bool sel = false; double value = 0; };
    double keyW = qMax(2.0, 1.0 / qMax(1e-9, tpp_) - 1.0);
    for (int i = 0; i < rows_.size(); ++i) {
        const DopeRow& r = rows_[i];
        if (!r.data) continue;
        double y = row_top(i);
        if (y + kRowH < kRulerH || y > height()) continue;
        QMap<double, Agg> marks;
        p.save();
        p.setRenderHint(QPainter::Antialiasing, false);
        p.setPen(QPen(r.color, 1.0));
        const double lineY = std::floor(y) + 12.5;
        for (const QString& c : r.curves) {
            const auto& list = keys_.value(c);
            QVector<QPair<double, double>> pts;
            pts.reserve(list.size());
            for (const DopeKey& k : list) {
                const bool selected = sel_.contains({c, k.t});
                double shown = k.t;
                if (selected) {
                    if (mode_ == Mode::Move) shown += drag_frames_;
                    else if (mode_ == Mode::Scale) shown = scale_pivot_ + (k.t - scale_pivot_) * scale_factor_;
                }
                // Quantise preview times so keys from several curves at the same frame still merge.
                shown = std::round(shown * 1000.0) / 1000.0;
                pts.append({shown, k.v});
                auto it = marks.find(shown);
                if (it == marks.end()) marks.insert(shown, Agg{selected, k.v});
                else {
                    it->sel = it->sel || selected;
                    if (r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ChannelSetChannel) it->value = k.v;
                }
            }
            if (pts.size() < 2) continue;
            std::sort(pts.begin(), pts.end(), [](const QPair<double, double>& a, const QPair<double, double>& b) {
                return a.first < b.first;
            });
            for (int j = 1; j < pts.size(); ++j) {
                if (std::abs(pts[j].second - pts[j - 1].second) > 1e-6) continue;
                double x1 = x_of(pts[j - 1].first) + 0.5 + keyW * 0.5;
                double x2 = x_of(pts[j].first) + 0.5 + keyW * 0.5;
                if (x2 < 0 || x1 > width()) continue;
                x1 = qMax(x1, -2.0);
                x2 = qMin(x2, width() + 2.0);
                if (x2 > x1) p.drawLine(QPointF(x1, lineY), QPointF(x2, lineY));
            }
        }
        p.restore();
        const bool isChannel = r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ChannelSetChannel;
        for (auto it = marks.begin(); it != marks.end(); ++it) {
            double x = x_of(it.key());
            QRectF kr(x + 0.5, y + 1.0, qMax(2.0, keyW), 22.5);
            if (kr.right() < 0 || kr.left() > width()) continue;
            if (it->sel && isChannel) {
                // Selected key on a channel: a halo, inner border and fill.
                QRectF outer = kr.adjusted(-3, -3, 3, 3);
                p.setPen(Qt::NoPen);
                p.setBrush(classic ? QColor(255, 255, 255) : selBg);
                p.drawRoundedRect(outer, 2.5, 2.5);
                p.setPen(QPen(selInk, 1.1));
                p.setBrush(classic ? QColor(255, 255, 255) : selBg);
                p.drawRect(kr);
            } else {
                p.setPen(Qt::NoPen);
                p.setBrush(it->sel ? selBg : r.color);
                p.drawRoundedRect(kr, qMin(4.5, kr.width() * 0.45), qMin(4.5, kr.width() * 0.45));
            }
            if (isChannel && show_key_values_ && kr.width() >= 32) {
                p.setPen(classic ? QColor(28, 28, 30) : (it->sel ? selInk : dope_contrasting_text(r.color)));
                QFont f = font();
                f.setPointSizeF(7.8);
                p.setFont(f);
                QString txt = QString::number(it->value, 'g', 4);
                QString el = p.fontMetrics().elidedText(txt, Qt::ElideRight, int(kr.width()) - 6);
                p.drawText(kr, Qt::AlignCenter, el);
            }
        }
    }

    // Ruler.
    p.fillRect(QRectF(0, 0, width(), kRulerH), rulerBg);
    p.setPen(gridLine);
    p.drawLine(QPointF(0, kRulerH - 0.5), QPointF(width(), kRulerH - 0.5));
    QFont rf = font();
    rf.setPointSizeF(8.2);
    p.setFont(rf);
    for (double t = first; t <= tRight + step * 0.5; t += step) {
        double x = x_of(t);
        if (x < -2 || x > width() + 2) continue;
        p.setPen(labelInk);
        p.drawText(QRectF(x + 5, 1, 80, 22), Qt::AlignVCenter | Qt::AlignLeft, QString::number(qRound64(t)));
    }
    // Playhead.
    double hx = x_of(time_);
    p.setPen(QPen(playheadLine, 1));
    p.drawLine(QPointF(hx, 0), QPointF(hx, height()));
    {
        const QString txt = format_number(time_);
        QFont mf = font();
        mf.setPointSizeF(8.4);
        mf.setBold(true);
        p.setFont(mf);
        double tw = p.fontMetrics().horizontalAdvance(txt);
        double mw = qMax(26.0, tw + 14.0);
        QPainterPath tag;
        QRectF box(hx - mw * 0.5, 1.5, mw, 17.0);
        tag.addRoundedRect(box, 3.0, 3.0);
        QPolygonF pointer;
        pointer << QPointF(hx - 5.0, 18.0) << QPointF(hx + 5.0, 18.0) << QPointF(hx, 25.0);
        p.setPen(Qt::NoPen);
        p.setBrush(playheadFill);
        p.drawPath(tag);
        p.drawPolygon(pointer);
        p.setPen(playheadInk);
        p.drawText(box, Qt::AlignCenter, txt);
    }

    if (mode_ == Mode::Marquee) {
        p.setPen(QPen(classic ? QColor(240, 240, 240) : theme_color("hi"), 1, Qt::DashLine));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(press_, last_).normalized());
    }
}

void DopeCanvas::mousePressEvent(QMouseEvent* e) {
    setFocus();
    press_ = last_ = e->position();
    drag_frames_ = 0;
    if (e->modifiers() & Qt::AltModifier) {
        mode_ = e->button() == Qt::RightButton ? Mode::Zoom : Mode::Pan;
        return;
    }
    if (e->button() == Qt::RightButton) {
        // The Dope Sheet menu is shown by DopeSheet through contextMenuEvent on the canvas parent; handled in DopeSheet.
        QWidget::mousePressEvent(e);
        return;
    }
    if (e->button() == Qt::MiddleButton) {
        mode_ = Mode::Pan;
        return;
    }
    if (e->button() != Qt::LeftButton) return;
    if (g_dope_tool == "dolly") { mode_ = Mode::Zoom; return; }
    if (g_dope_tool == "track") { mode_ = Mode::Pan; return; }
    if (g_dope_tool == "time") {
        double t = std::round(t_of(e->position().x()));
        time_ = t;
        emit timeDragged(t);
        mode_ = Mode::Scrub;
        update();
        return;
    }
    if (e->position().y() < kRulerH) {
        double t = std::round(t_of(e->position().x()));
        time_ = t;
        emit timeDragged(t);
        mode_ = Mode::Scrub;
        return;
    }
    if (g_dope_tool == "set" || g_dope_tool == "insert") {
        int r = row_at(e->position().y());
        if (r >= 0 && r < rows_.size() && rows_[r].data) {
            const QStringList rowCurves = editable_row_curves(r);
            QJsonArray clipCurves;
            for (const QString& c : rowCurves) if (is_clip_curve(c)) clipCurves.append(c);
            if (!clipCurves.isEmpty()) {
                double t = std::round(t_of(e->position().x()));
                last_insert_t_ = t;
                mode_ = Mode::Insert;
                exec("clipKeys", QJsonObject{{"curves", clipCurves}, {"insert", true}, {"time", t}});
                emit edited();
                return;
            }
            QJsonArray plugs;
            for (const QString& c : rowCurves)
                for (const QJsonValue& v : plugs_of_curve(c)) plugs.append(v);
            if (!plugs.isEmpty()) {
                double t = std::round(t_of(e->position().x()));
                last_insert_t_ = t;
                mode_ = Mode::Insert;
                exec("setKeyframe", QJsonObject{{"args", plugs}, {"time", t}, {"insert", true}});
                emit edited();
            }
        }
        return;
    }
    if (g_dope_tool == "scale" && !sel_.isEmpty()) {
        bool any = false;
        scale_pivot_ = 1e300;
        for (const auto& s : sel_)
            if (!locked_curves_.contains(s.first)) { scale_pivot_ = qMin(scale_pivot_, s.second); any = true; }
        if (!any) return;
        mode_ = Mode::Scale;
        scale_factor_ = 1.0;
        return;
    }
    KeyHit hit = key_at(e->position());
    if (g_dope_tool == "move_nearest") {
        int r = row_at(e->position().y());
        if (r >= 0 && r < rows_.size() && rows_[r].data) {
            double best = 1e9;
            for (const QString& c : editable_row_curves(r)) {
                for (const DopeKey& k : keys_.value(c)) {
                    double d = std::abs(e->position().x() - x_of(k.t));
                    if (d < best) { best = d; hit = {r, k.t}; }
                }
            }
        }
    }
    if (hit.row >= 0) {
        const DopeRow& r = rows_[hit.row];
        QSet<QPair<QString, double>> target;
        for (const QString& c : r.curves)
            for (const DopeKey& k : keys_.value(c))
                if (std::abs(k.t - hit.t) < 1e-6) target.insert({c, k.t});
        if (target.isEmpty()) target.insert({r.curves.value(0), hit.t});
        bool shift = e->modifiers() & Qt::ShiftModifier;
        bool ctrl = e->modifiers() & Qt::ControlModifier;
        if (ctrl) {
            for (const auto& k : target) sel_.remove(k);
        } else if (shift) {
            bool allSel = true;
            for (const auto& k : target) allSel = allSel && sel_.contains(k);
            for (const auto& k : target) { if (allSel) sel_.remove(k); else sel_.insert(k); }
        } else {
            bool allSel = true;
            for (const auto& k : target) allSel = allSel && sel_.contains(k);
            if (!allSel) {
                sel_ = target;
                collapse_click_ = false;
            } else {
                click_target_ = target;
                collapse_click_ = sel_.size() > target.size();
            }
        }
        mode_ = Mode::Move;
        drag_frames_ = 0;
        update();
        emit selectionChanged();
        return;
    }
    if (g_dope_tool == "move" && !sel_.isEmpty()) {
        mode_ = Mode::Move;
        return;
    }
    mode_ = Mode::Marquee;
    update();
}

void DopeCanvas::mouseMoveEvent(QMouseEvent* e) {
    QPointF pos = e->position();
    QPointF d = pos - last_;
    switch (mode_) {
    case Mode::Pan:
        t0_ -= d.x() * tpp_;
        update();
        break;
    case Mode::Zoom: {
        double f = std::exp(-d.x() * 0.005);
        double t = t_of(press_.x());
        tpp_ *= f;
        t0_ = t - press_.x() * tpp_;
        update();
        break;
    }
    case Mode::Move: {
        double delta = (pos.x() - press_.x()) * tpp_;
        drag_frames_ = time_snap_ ? std::round(delta) : delta;
        update();
        break;
    }
    case Mode::Scale: {
        double denom = t_of(press_.x()) - scale_pivot_;
        double numer = t_of(pos.x()) - scale_pivot_;
        if (std::abs(denom) > 1e-6) scale_factor_ = qBound(0.01, numer / denom, 1000.0);
        update();
        break;
    }
    case Mode::Scrub: {
        double t = std::round(t_of(pos.x()));
        time_ = t;
        emit timeDragged(t);
        update();
        break;
    }
    case Mode::Marquee:
        update();
        break;
    case Mode::Insert: {
        int r = row_at(pos.y());
        if (r >= 0 && r < rows_.size() && rows_[r].data) {
            double t = std::round(t_of(pos.x()));
            if (std::abs(t - last_insert_t_) > 1e-6) {
                last_insert_t_ = t;
                const QStringList rowCurves = editable_row_curves(r);
                QJsonArray clipCurves;
                for (const QString& c : rowCurves) if (is_clip_curve(c)) clipCurves.append(c);
                if (!clipCurves.isEmpty()) {
                    exec("clipKeys", QJsonObject{{"curves", clipCurves}, {"insert", true}, {"time", t}});
                    emit edited();
                } else {
                    QJsonArray plugs;
                    for (const QString& c : rowCurves)
                        for (const QJsonValue& v : plugs_of_curve(c)) plugs.append(v);
                    if (!plugs.isEmpty()) {
                        exec("setKeyframe", QJsonObject{{"args", plugs}, {"time", t}, {"insert", true}});
                        emit edited();
                    }
                }
            }
        }
        break;
    }
    case Mode::None: {
        int r = row_at(pos.y());
        if (r != hover_row_) { hover_row_ = r; emit hoverRowChanged(r); update(); }
        break;
    }
    }
    last_ = pos;
}

void DopeCanvas::mouseReleaseEvent(QMouseEvent* e) {
    if (mode_ == Mode::Marquee) {
        QRectF r = QRectF(press_, e->position()).normalized();
        bool shift = e->modifiers() & Qt::ShiftModifier;
        bool ctrl = e->modifiers() & Qt::ControlModifier;
        if (r.width() < 3 && r.height() < 3) {
            if (!shift && !ctrl) {
                sel_.clear();
                update();
                emit selectionChanged();
            }
        } else {
            QSet<QPair<QString, double>> target;
            double kw = qMax(2.0, 1.0 / qMax(1e-9, tpp_) - 1.0);
            for (int i = 0; i < rows_.size(); ++i) {
                const DopeRow& row = rows_[i];
                if (!row.data) continue;
                double y = row_top(i);
                if (y + 24 < r.top() || y > r.bottom()) continue;
                for (const QString& c : row.curves) {
                    for (const DopeKey& k : keys_.value(c)) {
                        double x = x_of(k.t);
                        QRectF kr(x, y, kw, 24);
                        if (kr.intersects(r)) target.insert({c, k.t});
                    }
                }
            }
            if (ctrl) {
                for (const auto& k : target) sel_.remove(k);
            } else if (shift) {
                for (const auto& k : target) sel_.insert(k);
            } else {
                sel_ = target;
            }
            update();
            emit selectionChanged();
        }
    } else if (mode_ == Mode::Move) {
        if (std::abs(drag_frames_) > 1e-9) {
            QJsonArray refs = editable_selected_refs();
            if (!refs.isEmpty()) {
                QSet<QPair<QString, double>> moved;
                for (const auto& s : sel_)
                    moved.insert({s.first, s.second + (locked_curves_.contains(s.first) ? 0.0 : drag_frames_)});
                sel_ = moved;
                update();
                if (refs_are_clip(refs)) exec("clipKeys", QJsonObject{{"keys", refs}, {"timeOffset", drag_frames_}});
                else exec("editKeys", QJsonObject{{"keys", refs}, {"timeOffset", drag_frames_}});
                emit edited();
            }
        } else if (collapse_click_ && !click_target_.isEmpty()) {
            sel_ = click_target_;
            update();
            emit selectionChanged();
        }
    } else if (mode_ == Mode::Scale) {
        QList<QPair<QString, double>> oldSel;
        QSet<QString> curveSet;
        QSet<QPair<QString, double>> lockedSel;
        for (const auto& s : sel_) {
            if (locked_curves_.contains(s.first)) { lockedSel.insert(s); continue; }
            oldSel.append({s.first, s.second});
            curveSet.insert(s.first);
        }
        if (std::abs(scale_factor_ - 1.0) > 1e-9 && !oldSel.isEmpty()) {
            const bool clipSel = !oldSel.isEmpty() && is_clip_curve(oldSel.first().first);
            if (clipSel) {
                QJsonArray refs;
                for (const auto& k : oldSel) {
                    const auto& list = keys_.value(k.first);
                    for (int i = 0; i < list.size(); ++i)
                        if (std::abs(list[i].t - k.second) < 1e-6) { refs.append(QJsonArray{k.first, i}); break; }
                }
                QSet<QPair<QString, double>> moved = lockedSel;
                for (const auto& s : oldSel) moved.insert({s.first, scale_pivot_ + (s.second - scale_pivot_) * scale_factor_});
                sel_ = moved;
                update();
                exec("clipKeys", QJsonObject{{"keys", refs}, {"timeScale", scale_factor_}, {"timePivot", scale_pivot_}});
                emit edited();
            } else {
                ask("selectKey", QJsonObject{{"clear", true}});
                for (const auto& k : oldSel) ask("selectKey", QJsonObject{{"args", QJsonArray{k.first}}, {"addTo", true}, {"time", k.second}});
                QSet<QPair<QString, double>> moved = lockedSel;
                for (const auto& s : oldSel) moved.insert({s.first, scale_pivot_ + (s.second - scale_pivot_) * scale_factor_});
                sel_ = moved;
                QJsonArray curves;
                for (const QString& c : curveSet) curves.append(c);
                update();
                exec("scaleKey", QJsonObject{{"args", curves}, {"selected", true}, {"timeScale", scale_factor_}, {"timePivot", scale_pivot_}});
                emit edited();
            }
        }
    }
    mode_ = Mode::None;
    drag_frames_ = 0;
    scale_factor_ = 1.0;
    collapse_click_ = false;
    click_target_.clear();
    update();
}

void DopeCanvas::wheelEvent(QWheelEvent* e) {
    double f = std::exp(-e->angleDelta().y() / 600.0);
    double x = e->position().x();
    double t = t_of(x);
    tpp_ = qBound(1e-4, tpp_ * f, 1000.0);
    t0_ = t - x * tpp_;
    if (key_edit_ && key_edit_->isVisible()) reposition_key_edit();
    update();
}

void DopeCanvas::mouseDoubleClickEvent(QMouseEvent* e) {
    if (e->button() != Qt::LeftButton) { QWidget::mouseDoubleClickEvent(e); return; }
    if (!show_key_values_) return;
    KeyHit hit = key_at(e->position());
    if (hit.row < 0 || hit.row >= rows_.size()) return;
    const DopeRow& r = rows_[hit.row];
    const bool isChannel = r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ChannelSetChannel;
    if (!isChannel || r.curves.isEmpty()) return;
    const double kw = qMax(2.0, 1.0 / qMax(1e-9, tpp_) - 1.0);
    if (kw < 32.0) return;
    mode_ = Mode::None;
    collapse_click_ = false;
    click_target_.clear();
    begin_key_edit(hit.row, hit.t);
    e->accept();
}

bool DopeCanvas::place_key_edit(int row, double t) {
    if (!key_edit_ || row < 0 || row >= rows_.size()) return false;
    const auto& list = keys_.value(key_edit_curve_);
    int idx = -1;
    for (int i = 0; i < list.size(); ++i)
        if (std::abs(list[i].t - t) < 1e-6) { idx = i; break; }
    if (idx < 0) return false;
    const double kw = qMax(2.0, 1.0 / qMax(1e-9, tpp_) - 1.0);
    const double x = x_of(t);
    const double y = row_top(row);
    const double textW = double(key_edit_->fontMetrics().horizontalAdvance(key_edit_->text())) + 18.0;
    const double w = qBound(56.0, qMax(kw, textW), qMin(220.0, double(qMax(56, width() - 2))));
    const double h = 19.0;
    double gx = x + 0.5 + (kw - w) * 0.5;
    gx = qBound(0.0, gx, qMax(0.0, width() - w));
    double gy = y + (kRowH - h) * 0.5;
    gy = qBound(double(kRulerH), gy, qMax(double(kRulerH), height() - h));
    key_edit_->setGeometry(int(std::round(gx)), int(std::round(gy)), int(w), int(h));
    return true;
}

void DopeCanvas::reposition_key_edit() {
    if (!key_edit_ || !key_edit_->isVisible()) return;
    if (key_edit_row_key_.isEmpty()) {
        cancel_key_edit();
        return;
    }
    for (int i = 0; i < rows_.size(); ++i) {
        const DopeRow& r = rows_[i];
        if (r.key != key_edit_row_key_) continue;
        if (r.kind != DopeRow::Kind::ChannelRow && r.kind != DopeRow::Kind::ChannelSetChannel) break;
        if (!r.curves.contains(key_edit_curve_)) break;
        if (place_key_edit(i, key_edit_t_)) return;
        break;
    }
    cancel_key_edit();
}

void DopeCanvas::begin_key_edit(int row, double t) {
    if (key_edit_ && key_edit_->isVisible()) commit_key_edit();
    if (row < 0 || row >= rows_.size()) return;
    const DopeRow& r = rows_[row];
    if (r.curves.isEmpty()) return;
    const QString curve = r.curves.value(0);
    if (locked_curves_.contains(curve)) return;
    const auto& list = keys_.value(curve);
    int idx = -1;
    for (int i = 0; i < list.size(); ++i)
        if (std::abs(list[i].t - t) < 1e-6) { idx = i; break; }
    if (idx < 0) return;
    if (!key_edit_) {
        key_edit_ = new QLineEdit(this);
        key_edit_->setObjectName("dopeKeyValueEdit");
        key_edit_->setAlignment(Qt::AlignCenter);
        key_edit_->installEventFilter(this);
        connect(key_edit_, &QLineEdit::returnPressed, this, [this] {
            commit_key_edit();
            setFocus();
        });
        connect(key_edit_, &QLineEdit::editingFinished, this, [this] {
            if (!key_edit_ || !key_edit_->isVisible()) return;
            if (key_edit_cancel_) { key_edit_cancel_ = false; return; }
            commit_key_edit();
        });
    }
    key_edit_row_key_ = r.key;
    key_edit_curve_ = curve;
    key_edit_t_ = list[idx].t;
    key_edit_cancel_ = false;
    // Lossless round-trip text: the shortest exact double shows in the editor and an unchanged Enter writes nothing.
    char buf[64];
    const auto conv = std::to_chars(buf, buf + sizeof(buf), list[idx].v);
    key_edit_->setText(conv.ec == std::errc() ? QString::fromLatin1(buf, int(conv.ptr - buf)) : QString::number(list[idx].v, 'g', 17));
    if (!place_key_edit(row, key_edit_t_)) {
        key_edit_row_key_.clear();
        key_edit_curve_.clear();
        key_edit_t_ = 0;
        return;
    }
    key_edit_->show();
    key_edit_->raise();
    key_edit_->setFocus();
    key_edit_->selectAll();
}

void DopeCanvas::commit_key_edit() {
    if (!key_edit_ || !key_edit_->isVisible()) return;
    const QString text = key_edit_->text().trimmed();
    const QString curve = key_edit_curve_;
    const double t = key_edit_t_;
    key_edit_->hide();
    key_edit_row_key_.clear();
    key_edit_curve_.clear();
    key_edit_t_ = 0;
    key_edit_cancel_ = false;
    bool ok = false;
    const double v = text.toDouble(&ok);
    if (!ok || curve.isEmpty() || locked_curves_.contains(curve)) return;
    const auto& list = keys_.value(curve);
    int idx = -1;
    for (int i = 0; i < list.size(); ++i)
        if (std::abs(list[i].t - t) < 1e-6) { idx = i; break; }
    if (idx < 0) return;
    if (list[idx].v == v) return;
    QJsonArray refs;
    refs.append(QJsonArray{curve, idx});
    if (is_clip_curve(curve)) exec("clipKeys", QJsonObject{{"keys", refs}, {"value", v}});
    else exec("editKeys", QJsonObject{{"keys", refs}, {"value", v}});
    emit edited();
}

void DopeCanvas::cancel_key_edit() {
    if (!key_edit_) return;
    key_edit_cancel_ = true;
    key_edit_row_key_.clear();
    key_edit_curve_.clear();
    key_edit_t_ = 0;
    key_edit_->hide();
    key_edit_cancel_ = false;
}

bool DopeCanvas::eventFilter(QObject* watched, QEvent* ev) {
    if (watched == key_edit_ && ev->type() == QEvent::KeyPress) {
        auto* ke = static_cast<QKeyEvent*>(ev);
        if (ke->key() == Qt::Key_Escape) {
            cancel_key_edit();
            setFocus();
            return true;
        }
    }
    return QWidget::eventFilter(watched, ev);
}

void DopeCanvas::keyPressEvent(QKeyEvent* e) {
    const bool plain = !(e->modifiers() & (Qt::ControlModifier | Qt::AltModifier | Qt::MetaModifier));
    if ((e->modifiers() & Qt::ControlModifier) && e->key() == Qt::Key_A) {
        select_all_keys();
        return;
    }
    if (e->key() == Qt::Key_Delete || e->key() == Qt::Key_Backspace) {
        QJsonArray refs = editable_selected_refs();
        if (!refs.isEmpty()) {
            QSet<QPair<QString, double>> lockedSel;
            for (const auto& s : sel_)
                if (locked_curves_.contains(s.first)) lockedSel.insert(s);
            sel_ = lockedSel;
            update();
            if (refs_are_clip(refs)) exec("clipKeys", QJsonObject{{"keys", refs}, {"delete", true}});
            else exec("editKeys", QJsonObject{{"keys", refs}, {"delete", true}});
            emit edited();
        }
    } else if (plain && e->key() == Qt::Key_A) {
        frame_all();
    } else if (plain && e->key() == Qt::Key_F) {
        frame_selection();
    } else if (plain && e->key() == Qt::Key_G) {
        frame_playback_range();
    } else if (plain && e->key() == Qt::Key_T) {
        center_current_time();
    } else {
        QWidget::keyPressEvent(e);
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Outliner / canvas splitter

static constexpr int kDopeOutlinerMinWidth = 180;
static constexpr int kDopeOutlinerHandleWidth = 10;
static constexpr int kDopeCanvasMinWidth = 220;

class DopeHandle : public QWidget {
public:
    explicit DopeHandle(DopeSplitContainer* owner);
protected:
    void paintEvent(QPaintEvent*) override;
    void mousePressEvent(QMouseEvent*) override;
    void mouseMoveEvent(QMouseEvent*) override;
    void mouseReleaseEvent(QMouseEvent*) override;
    void enterEvent(QEnterEvent*) override { hover_ = true; update(); }
    void leaveEvent(QEvent*) override { hover_ = false; update(); }
private:
    DopeSplitContainer* owner_;
    QPoint press_global_;
    int start_width_ = 0;
    bool dragging_ = false;
    bool was_collapsed_ = false;
    bool hover_ = false;
};

class DopeSplitContainer : public QWidget {
public:
    explicit DopeSplitContainer(QWidget* parent = nullptr) : QWidget(parent) {
        setObjectName("dopeSplitContainer");
        setMinimumSize(120, 80);
        handle_ = new DopeHandle(this);
    }
    void setChildren(DopeOutliner* outliner, DopeCanvas* canvas) {
        outliner_ = outliner;
        canvas_ = canvas;
        outliner_->setParent(this);
        canvas_->setParent(this);
        collapsed_ = false;
        panel_width_ = 230;
        expanded_width_ = 230;
        outliner_->show();
        handle_->raise();
        layoutChildren();
    }
    bool isCollapsed() const { return collapsed_; }
    int panelWidth() const { return collapsed_ ? 0 : panel_width_; }
    int expandedWidth() const { return qMax(expanded_width_, kDopeOutlinerMinWidth); }
    void setPanelWidth(int w) {
        if (!outliner_) return;
        if (w < kDopeOutlinerMinWidth) { collapse(); return; }
        int maxW = maxPanelWidth();
        if (maxW < kDopeOutlinerMinWidth) { collapse(); return; }
        if (collapsed_) { collapsed_ = false; outliner_->show(); }
        panel_width_ = qBound(kDopeOutlinerMinWidth, w, maxW);
        expanded_width_ = qMax(expanded_width_, panel_width_);
        layoutChildren();
    }
    void collapse() {
        if (!outliner_ || collapsed_) return;
        expanded_width_ = qMax(expanded_width_, panel_width_);
        collapsed_ = true;
        panel_width_ = 0;
        outliner_->hide();
        layoutChildren();
    }
    void expand() {
        if (!outliner_) return;
        int maxW = maxPanelWidth();
        if (maxW < kDopeOutlinerMinWidth) { collapse(); return; }
        collapsed_ = false;
        outliner_->show();
        panel_width_ = qBound(kDopeOutlinerMinWidth, expandedWidth(), maxW);
        expanded_width_ = qMax(expanded_width_, panel_width_);
        layoutChildren();
    }
    void togglePanel() { if (collapsed_) expand(); else collapse(); }
protected:
    void resizeEvent(QResizeEvent*) override { layoutChildren(); }
private:
    int maxPanelWidth() const { return qMax(0, width() - kDopeOutlinerHandleWidth - kDopeCanvasMinWidth); }
    void layoutChildren() {
        if (!handle_ || !canvas_) return;
        const int W = width(), H = height(), hw = kDopeOutlinerHandleWidth;
        if (!outliner_ || collapsed_ || maxPanelWidth() < kDopeOutlinerMinWidth) {
            if (outliner_ && !collapsed_) {
                expanded_width_ = qMax(expanded_width_, panel_width_);
                collapsed_ = true;
                panel_width_ = 0;
            }
            if (outliner_) outliner_->hide();
            handle_->setGeometry(0, 0, hw, H);
            canvas_->setGeometry(hw, 0, qMax(0, W - hw), H);
            handle_->raise();
            return;
        }
        int maxW = maxPanelWidth();
        panel_width_ = qBound(kDopeOutlinerMinWidth, panel_width_, maxW);
        expanded_width_ = qMax(expanded_width_, panel_width_);
        outliner_->setGeometry(0, 0, panel_width_, H);
        handle_->setGeometry(panel_width_, 0, hw, H);
        canvas_->setGeometry(panel_width_ + hw, 0, qMax(0, W - panel_width_ - hw), H);
        handle_->raise();
    }
    DopeOutliner* outliner_ = nullptr;
    DopeCanvas* canvas_ = nullptr;
    DopeHandle* handle_ = nullptr;
    bool collapsed_ = false;
    int panel_width_ = 230;
    int expanded_width_ = 230;
};

DopeHandle::DopeHandle(DopeSplitContainer* owner) : QWidget(owner), owner_(owner) {
    setObjectName("dopeSplitHandle");
    setCursor(Qt::SplitHCursor);
    setMouseTracking(true);
    setToolTip("Drag to resize the outliner; click to collapse or expand");
}

void DopeHandle::paintEvent(QPaintEvent*) {
    QPainter p(this);
    const bool classic = classic_theme();
    p.fillRect(rect(), classic ? (owner_->isCollapsed() ? QColor(36, 36, 36) : QColor(27, 27, 27))
                               : (owner_->isCollapsed() ? theme_color("chrome") : theme_color("base")));
    p.fillRect(QRectF(width() - 1, 0, 1, height()), classic ? QColor(18, 18, 18) : theme_color("border"));
    if (hover_ || dragging_) {
        QColor grip = classic ? (dragging_ ? QColor(120, 170, 205) : QColor(92, 92, 96))
                              : (dragging_ ? theme_color("hi") : theme_color("handle"));
        p.setPen(Qt::NoPen);
        p.setBrush(grip);
        for (int i = -1; i <= 1; ++i) p.drawEllipse(QPointF(width() * 0.5, height() * 0.5 + i * 6), 1.2, 1.2);
    }
}

void DopeHandle::mousePressEvent(QMouseEvent* e) {
    if (e->button() != Qt::LeftButton) { QWidget::mousePressEvent(e); return; }
    press_global_ = e->globalPosition().toPoint();
    start_width_ = owner_->panelWidth();
    was_collapsed_ = owner_->isCollapsed();
    dragging_ = false;
    e->accept();
}

void DopeHandle::mouseMoveEvent(QMouseEvent* e) {
    if (!(e->buttons() & Qt::LeftButton)) return;
    int dx = e->globalPosition().toPoint().x() - press_global_.x();
    if (!dragging_ && std::abs(dx) > 3) dragging_ = true;
    if (!dragging_) return;
    if (was_collapsed_) {
        if (dx > 4) owner_->setPanelWidth(kDopeOutlinerMinWidth + (dx - 4));
        else owner_->collapse();
    } else {
        int target = start_width_ + dx;
        if (target < kDopeOutlinerMinWidth) owner_->collapse();
        else owner_->setPanelWidth(target);
    }
    update();
}

void DopeHandle::mouseReleaseEvent(QMouseEvent* e) {
    if (e->button() != Qt::LeftButton) { QWidget::mouseReleaseEvent(e); return; }
    int dx = e->globalPosition().toPoint().x() - press_global_.x();
    if (!dragging_) owner_->togglePanel();
    else if (was_collapsed_ && dx <= 4) owner_->collapse();
    dragging_ = false;
    update();
}

} // namespace az

namespace az {

void DopeCanvas::leaveEvent(QEvent*) {
    if (hover_row_ != -1) {
        hover_row_ = -1;
        emit hoverRowChanged(-1);
        update();
    }
}

void DopeCanvas::contextMenuEvent(QContextMenuEvent* e) {
    emit contextRequested(e->globalPos());
    e->accept();
}

// ---------------------------------------------------------------------------------------------------------------------
// Dope Sheet editor

DopeSheet::DopeSheet(QWidget* parent) : QWidget(parent) {
    setWindowTitle("Dope Sheet");
    display_checks_ = {"timeEditor", "attributes", "setMembers", "connected", "showNamespace", "organizeByLayer", "organizeByClip", "autoExpandLayers"};
    setObjectName("dopeSheet");
    auto* l = new QVBoxLayout(this);
    l->setContentsMargins(0, 0, 0, 0);
    l->setSpacing(0);
    build_menus(l);
    build_toolbar(l);
    split_ = new DopeSplitContainer(this);
    outliner_ = new DopeOutliner(split_);
    canvas_ = new DopeCanvas(split_);
    split_->setChildren(outliner_, canvas_);
    l->addWidget(split_, 1);

    connect(Host::get(), &Host::sceneChanged, this, [this] {
        if (isVisible() && !suppress_scene_refresh_) refresh();
    });
    connect(Host::get(), &Host::traxSelectionChanged, this, [this] {
        if (isVisible() && !suppress_scene_refresh_) refresh();
    });
    connect(canvas_, &DopeCanvas::edited, this, [this] { refresh(); });
    connect(canvas_, &DopeCanvas::selectionChanged, this, [this] {
        if (syncing_selection_) return;
        row_anchor_key_.clear();
        shift_adds_range_ = false;
        shift_range_base_.clear();
        selection_drag_base_.clear();
        selected_rows_.clear();
        outliner_->set_selected_rows({});
        canvas_->set_selected_rows({});
        outliner_->set_active_curves(selected_key_curves());
        update_fields();
        set_scene_key_selection();
    });
    connect(canvas_, &DopeCanvas::timeDragged, this, [this](double t) {
        time_ = t;
        exec_quiet("currentTime", QJsonObject{{"args", QJsonArray{t}}});
        Host::get()->poke();
        update_fields();
    });
    connect(canvas_, &DopeCanvas::contextRequested, this, [this](const QPoint& gp) { show_canvas_context(gp); });
    connect(canvas_, &DopeCanvas::hoverRowChanged, this, [this](int row) {
        outliner_->set_hover_row(row);
    });
    connect(outliner_, &DopeOutliner::rowClicked, this, &DopeSheet::on_row_clicked);
    connect(outliner_, &DopeOutliner::rowsDragged, this, &DopeSheet::on_rows_dragged);
    connect(outliner_, &DopeOutliner::rowContextMenu, this, &DopeSheet::on_row_context);
    connect(outliner_, &DopeOutliner::emptyClicked, this, [this] {
        row_anchor_key_.clear();
        shift_adds_range_ = false;
        shift_range_base_.clear();
        selection_drag_base_.clear();
        selected_rows_.clear();
        outliner_->set_selected_rows({});
        outliner_->set_active_curves({});
        syncing_selection_ = true;
        canvas_->set_selected_rows({});
        canvas_->set_selected_keys({}, false);
        syncing_selection_ = false;
        update_fields();
        set_scene_key_selection();
    });
    connect(outliner_, &DopeOutliner::plusClicked, this, [this] {
        QSet<QString> picked = selected_key_curves();
        if (picked.isEmpty()) picked = row_selected_curves();
        create_channel_set(picked);
    });
    connect(outliner_, &DopeOutliner::setRenameRequested, this, [this](const QString& id) {
        if (outliner_ && !id.isEmpty()) outliner_->edit_set_name(id);
    });
    connect(outliner_, &DopeOutliner::setRenamed, this, [this](const QString& id, const QString& name) {
        const QString clean = name.trimmed();
        if (clean.isEmpty() || clean == id) return;
        suppress_scene_refresh_ = true;
        exec_quiet("rename", QJsonObject{{"args", QJsonArray{id, clean}}});
        suppress_scene_refresh_ = false;
        refresh();
    });
    connect(outliner_, &DopeOutliner::scrollChanged, this, [this](int y) { canvas_->set_scroll(y); });
    refresh_playback_range();
    refresh();
}

void DopeSheet::showEvent(QShowEvent* e) {
    QWidget::showEvent(e);
    if (!splitter_initialized_) {
        splitter_initialized_ = true;
        QTimer::singleShot(0, this, [this] {
            if (split_) split_->setPanelWidth(230);
            refresh_playback_range();
            refresh();
            if (first_frame_) {
                first_frame_ = false;
                if (clip_mode_) canvas_->frame_all();
                else if (play_max_ > play_min_) canvas_->frame_playback_range();
                else canvas_->frame_all();
            }
            if (canvas_) canvas_->setFocus();
        });
    } else {
        refresh_playback_range();
        refresh();
    }
}

void DopeSheet::refresh_playback_range() {
    double lo = ask("playbackOptions", QJsonObject{{"query", true}, {"queried", QJsonArray{"minTime"}}}).toDouble(10);
    double hi = ask("playbackOptions", QJsonObject{{"query", true}, {"queried", QJsonArray{"maxTime"}}}).toDouble(190);
    if (!(hi > lo)) hi = lo + 100;
    play_min_ = lo;
    play_max_ = hi;
    if (canvas_) canvas_->set_play_range(play_min_, play_max_);
}

QString DopeSheet::humanize_channel(const QString& ch) const {
    QString base = ch, suffix;
    const int sp = ch.indexOf(" (");
    if (sp >= 0) {
        base = ch.left(sp);
        suffix = ch.mid(sp);
    }
    QString out;
    for (int i = 0; i < base.size(); ++i) {
        const QChar c = base[i];
        if (i > 0 && c.isUpper() && (base[i - 1].isLower() || base[i - 1].isDigit())) out += ' ';
        out += c;
    }
    if (!out.isEmpty()) out[0] = out[0].toUpper();
    return out + suffix;
}

QSet<QString> DopeSheet::selected_key_curves() const {
    QSet<QString> out;
    if (!canvas_) return out;
    for (const auto& s : canvas_->selected_keys()) out.insert(s.first);
    return out;
}

QSet<QString> DopeSheet::row_selected_curves() const {
    QSet<QString> out;
    for (const DopeRow& r : rows_)
        if (selected_rows_.contains(r.key))
            for (const QString& c : r.curves) out.insert(c);
    return out;
}

QSet<QString> DopeSheet::filtered_curves_all() const {
    QSet<QString> out;
    for (const DopeRow& r : rows_) {
        if (!r.data) continue;
        if (r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ChannelSetChannel)
            for (const QString& c : r.curves) out.insert(c);
    }
    if (out.isEmpty()) {
        for (const DopeRow& r : rows_)
            if (r.data) for (const QString& c : r.curves) out.insert(c);
    }
    return out;
}

QSet<QString> DopeSheet::target_curves() const {
    QSet<QString> s = selected_key_curves();
    if (s.isEmpty()) s = row_selected_curves();
    if (s.isEmpty()) s = filtered_curves_all();
    return s;
}

QList<QPair<QString, int>> DopeSheet::selected_refs() const {
    QList<QPair<QString, int>> out;
    if (!canvas_) return out;
    for (const auto& s : canvas_->selected_keys()) {
        const auto& v = keys_.value(s.first);
        for (int i = 0; i < v.size(); ++i)
            if (std::abs(v[i].t - s.second) < 1e-6) { out.append({s.first, i}); break; }
    }
    return out;
}

QJsonArray DopeSheet::target_plugs() const {
    if (clip_mode_) return QJsonArray();
    QSet<QString> curves = target_curves();
    QJsonArray out;
    QSet<QString> seen;
    auto add_curve = [&](const DopeCurveData& c) {
        if (!curves.contains(c.curve) || c.plug.isEmpty() || seen.contains(c.plug)) return;
        seen.insert(c.plug);
        out.append(c.plug);
    };
    for (const DopeObjectData& o : objects_) {
        for (const DopeCurveData& c : o.curves) add_curve(c);
        for (const auto& sc : o.shapeCurves)
            for (const DopeCurveData& c : sc) add_curve(c);
    }
    return out;
}

bool DopeSheet::sync_selection() {
    auto keys = canvas_->selected_times();
    if (!clip_mode_) {
        ask("selectKey", QJsonObject{{"clear", true}});
        for (const auto& k : keys) ask("selectKey", QJsonObject{{"args", QJsonArray{k.first}}, {"addTo", true}, {"time", k.second}});
    }
    return !keys.isEmpty();
}

void DopeSheet::set_scene_key_selection() {
    if (!canvas_ || clip_mode_) return;
    auto keys = canvas_->selected_times();
    ask("selectKey", QJsonObject{{"clear", true}});
    for (const auto& k : keys) ask("selectKey", QJsonObject{{"args", QJsonArray{k.first}}, {"addTo", true}, {"time", k.second}});
}

bool DopeSheet::object_matches_filters(const DopeObjectData& o) const {
    if (show_dag_only_ && !o.dag) return false;
    if (show_obj_filters_.isEmpty()) return true;
    bool match = false;
    for (const QString& k : show_obj_filters_)
        if (object_kind_matches(o, k)) { match = true; break; }
    return invert_shown_ ? !match : match;
}

bool DopeSheet::channel_matches_filters(const DopeObjectData& o, const DopeCurveData& c) const {
    if (!search_text_.isEmpty()) {
        if (!channel_label(c).contains(search_text_, Qt::CaseInsensitive) &&
            !c.channel.contains(search_text_, Qt::CaseInsensitive) &&
            !object_label(o).contains(search_text_, Qt::CaseInsensitive))
            return false;
    }
    if (show_attr_filters_.isEmpty()) return true;
    bool match = false;
    for (const QString& k : show_attr_filters_) {
        if (k.startsWith("attr:")) {
            if (c.attrName == k.mid(5)) { match = true; break; }
        } else if (channel_kind_matches(o, c, k)) {
            match = true;
            break;
        }
    }
    return invert_shown_ ? !match : match;
}

QJsonObject DopeSheet::run_curves(const QString& range) const {
    QStringList nodes;
    if (!auto_load_) {
        nodes = loaded_nodes_;
    } else {
        for (const QJsonValue& v : ask("ls", QJsonObject{{"selection", true}, {"long", true}}).toArray()) {
            const QString s = v.toString();
            if (!s.isEmpty() && !nodes.contains(s)) nodes << s;
        }
    }
    // Include the shapes of the loaded/selected objects so shape animation reaches the Shape rows.
    const QStringList base = nodes;
    for (const QString& s : base) {
        for (const QJsonValue& v : ask("listRelatives", QJsonObject{{"args", QJsonArray{s}}, {"shapes", true}, {"fullPath", true}}).toArray()) {
            const QString sp = v.toString();
            if (!sp.isEmpty() && !nodes.contains(sp)) nodes << sp;
        }
    }
    if (hierarchy_below_ && !nodes.isEmpty()) {
        QStringList expanded;
        for (const QString& s : nodes) {
            if (!expanded.contains(s)) expanded << s;
            for (const QJsonValue& d : ask("listRelatives", QJsonObject{{"args", QJsonArray{s}}, {"allDescendents", true}, {"fullPath", true}}).toArray()) {
                const QString dp = d.toString();
                if (!dp.isEmpty() && !expanded.contains(dp)) expanded << dp;
            }
        }
        nodes = expanded;
    }
    if (nodes.isEmpty()) {
        QJsonObject tmp = query("animCurves", range).toObject();
        return QJsonObject{{"time", tmp["time"]}, {"objects", QJsonArray()}};
    }
    return query("animCurves", range + ";nodes=" + nodes.join(',')).toObject();
}

void DopeSheet::refresh() {
    if (!canvas_ || !outliner_) return;
    const QJsonArray selected_clips = Host::get()->trax_selection();
    clip_mode_ = !selected_clips.isEmpty();
    clip_selected_count_ = selected_clips.size();
    QJsonObject r;
    if (clip_mode_) {
        const QByteArray arg = QJsonDocument(selected_clips).toJson(QJsonDocument::Compact);
        r = query("clipAnimCurves", QString::fromUtf8(arg)).toObject();
        if (r["matched"].toInt(0) <= 0) {
            clip_mode_ = false;
            clip_selected_count_ = 0;
            r = run_curves("1:0:1");
        } else if (!r.contains("objects")) {
            r = QJsonObject{{"time", time_}, {"objects", QJsonArray()}};
        }
    } else {
        r = run_curves("1:0:1");
    }
    time_ = r["time"].toDouble(1);
    objects_.clear();
    keys_.clear();
    QVector<DopeObjectData> loaded;
    for (const QJsonValue& ov : r["objects"].toArray()) {
        const QJsonObject oo = ov.toObject();
        DopeObjectData obj;
        obj.path = oo["node"].toString();
        obj.name = oo["name"].toString().isEmpty() ? obj.path.section('|', -1) : oo["name"].toString();
        obj.rowId = oo["rowId"].toString();
        obj.clipSource = oo["clipSource"].toString();
        obj.clipCharacter = oo["clipCharacter"].toString();
        for (const QJsonValue& nv : oo["clips"].toArray()) obj.clipNames << nv.toString();
        for (const QJsonValue& cv : oo["curves"].toArray()) {
            const QJsonObject co = cv.toObject();
            DopeCurveData c;
            c.curve = co["curve"].toString();
            c.channel = co["channel"].toString();
            c.shortChannel = co["shortChannel"].toString();
            c.plug = co["plug"].toString();
            c.node = obj.path;
            c.attrName = c.channel;
            const int lpar = c.channel.indexOf(" (");
            if (lpar >= 0) c.attrName = c.channel.left(lpar);
            c.component = co["component"].toInt(-1);
            c.curveType = co["curveType"].toString();
            if (c.curveType.isEmpty()) c.curveType = ask("nodeType", QJsonObject{{"args", QJsonArray{c.curve}}}).toString();
            c.locked = co["locked"].toBool();
            c.muted = co["muted"].toBool();
            c.clipSource = co["clipSource"].toString();
            c.clipCharacter = co["clipCharacter"].toString();
            c.sourceMember = co["sourceMember"].toInt(-1);
            for (const QJsonValue& nv : co["clips"].toArray()) c.clipNames << nv.toString();
            for (const QJsonValue& kv : co["keys"].toArray()) {
                const QJsonArray ka = kv.toArray();
                DopeKey k;
                k.t = ka.at(0).toDouble();
                k.v = ka.at(1).toDouble();
                k.breakdown = ka.size() > 6 ? ka.at(6).toBool() : false;
                c.keys.append(k);
            }
            keys_.insert(c.curve, c.keys);
            obj.curves.append(c);
        }
        if (obj.curves.isEmpty()) continue;
        // Metadata for this object once.
        obj.type = ask("nodeType", QJsonObject{{"args", QJsonArray{obj.path}}}).toString();
        if (obj.type.isEmpty()) obj.type = "transform";
        const QJsonValue dagList = ask("ls", QJsonObject{{"args", QJsonArray{obj.path}}, {"dag", true}});
        obj.dag = dagList.isArray() && dagList.toArray().contains(obj.path);
        for (const QJsonValue& sv : ask("listRelatives", QJsonObject{{"args", QJsonArray{obj.path}}, {"shapes", true}, {"fullPath", true}}).toArray()) {
            const QString sp = sv.toString();
            QString st = ask("nodeType", QJsonObject{{"args", QJsonArray{sp}}}).toString();
            if (st.isEmpty()) st = "mesh";
            obj.shapeTypes << st;
            QJsonArray anim = ask("listConnections", QJsonObject{{"args", QJsonArray{sp}}, {"source", true}, {"destination", false}, {"type", "animCurve"}}).toArray();
            if (!anim.isEmpty()) obj.animatedShapes << sp;
        }
        auto list_attrs = [&](const char* flag) {
            QSet<QString> out;
            QJsonObject call{{"args", QJsonArray{obj.path}}};
            if (flag) call[flag] = true;
            for (const QJsonValue& v : ask("listAttr", call).toArray()) out.insert(v.toString());
            return out;
        };
        obj.keyableAttrs = list_attrs("keyable");
        obj.visibleAttrs = list_attrs("visible");
        obj.userDefinedAttrs = list_attrs("userDefined");
        loaded.append(obj);
    }
    // Shape nodes that came back from an explicit node query become Shape rows of their parent object.
    QHash<QString, int> by_path;
    for (int i = 0; i < loaded.size(); ++i) by_path.insert(loaded[i].path, i);
    QSet<int> merged;
    auto is_shape_type = [](const QString& t) {
        return t == "mesh" || t.startsWith("nurbs") || t.contains("subdiv") || t == "lattice" || t == "camera" || t == "locator";
    };
    for (int i = 0; i < loaded.size() && !clip_mode_; ++i) {
        DopeObjectData& shape = loaded[i];
        if (!is_shape_type(shape.type)) continue;
        const QJsonArray parents = ask("listRelatives", QJsonObject{{"args", QJsonArray{shape.path}}, {"parent", true}, {"fullPath", true}}).toArray();
        int parent = -1;
        for (const QJsonValue& pv : parents) {
            const auto it = by_path.constFind(pv.toString());
            if (it != by_path.constEnd() && it.value() != i) { parent = it.value(); break; }
        }
        if (parent < 0) continue;
        DopeObjectData& po = loaded[parent];
        po.shapeCurves.insert(shape.path, shape.curves);
        if (!po.animatedShapes.contains(shape.path)) po.animatedShapes << shape.path;
        merged.insert(i);
    }
    for (int i = 0; i < loaded.size(); ++i)
        if (!merged.contains(i)) objects_.append(loaded[i]);
    refresh_playback_range();
    load_channel_sets();
    rebuild_rows();
    if (clip_mode_) {
        QStringList names;
        for (const QJsonValue& v : selected_clips) {
            const QJsonObject o = v.toObject();
            names << o["character"].toString() + "|" + o["clip"].toString();
        }
        const QString key = names.join(',');
        if (key != clip_view_key_) {
            clip_view_key_ = key;
            if (canvas_) canvas_->frame_all();
        }
    } else {
        clip_view_key_.clear();
    }
    if (auto_frame_ && canvas_) {
        if (canvas_->selected_keys().isEmpty()) canvas_->frame_all();
        else canvas_->frame_selection();
    }
}

QString DopeSheet::channel_label(const DopeCurveData& c) const {
    const int mode = display_radio_.value("channelNames", 0);
    if (mode == 1) return c.channel;
    if (mode == 2) return c.shortChannel.isEmpty() ? c.channel : c.shortChannel;
    return humanize_channel(c.channel);
}

QString DopeSheet::object_label(const DopeObjectData& o) const {
    QString label = display_checks_.contains("showNamespace") ? o.name : o.name.section(':', -1);
    return label + clip_suffix(o);
}

QString DopeSheet::object_key(const DopeObjectData& o) const {
    return o.rowId.isEmpty() ? o.path : o.rowId;
}

QString DopeSheet::clip_suffix(const DopeObjectData& o) const {
    if (!clip_mode_ || clip_selected_count_ <= 1 || o.clipNames.isEmpty()) return {};
    return " [" + o.clipNames.join(", ") + "]";
}

QVector<const DopeObjectData*> DopeSheet::object_order() const {
    QVector<const DopeObjectData*> out;
    out.reserve(objects_.size());
    for (const DopeObjectData& o : objects_) out.append(&o);
    if (display_radio_.value("sortOrder", 0) == 1) {
        std::stable_sort(out.begin(), out.end(), [](const DopeObjectData* a, const DopeObjectData* b) {
            if (a->type != b->type) return a->type < b->type;
            return a->name.compare(b->name, Qt::CaseInsensitive) < 0;
        });
    }
    return out;
}

QVector<const DopeCurveData*> DopeSheet::display_curves(const DopeObjectData& o) const {
    QVector<const DopeCurveData*> out;
    for (const DopeCurveData& c : o.curves) {
        if (!channel_matches_filters(o, c) || hidden_curves_.contains(c.curve)) continue;
        out.append(&c);
    }
    const int order = display_radio_.value("attributeOrder", 0);
    if (order != 0) {
        std::stable_sort(out.begin(), out.end(), [&](const DopeCurveData* a, const DopeCurveData* b) {
            const int cmp = channel_label(*a).compare(channel_label(*b), Qt::CaseInsensitive);
            return order == 1 ? cmp < 0 : cmp > 0;
        });
    }
    return out;
}

void DopeSheet::begin_undo() { exec_quiet("undoInfo", QJsonObject{{"openChunk", true}}); }
void DopeSheet::end_undo() { exec_quiet("undoInfo", QJsonObject{{"closeChunk", true}}); }

void DopeSheet::load_channel_sets() {
    sets_.clear();
    QHash<QString, QString> plug_to_curve;
    for (const DopeObjectData& o : objects_) {
        for (const DopeCurveData& c : o.curves)
            if (!c.plug.isEmpty()) plug_to_curve.insert(c.plug, c.curve);
        for (const auto& sc : o.shapeCurves)
            for (const DopeCurveData& c : sc)
                if (!c.plug.isEmpty()) plug_to_curve.insert(c.plug, c.curve);
    }
    auto add_set = [&](const QString& name) {
        if (name.isEmpty()) return;
        QStringList members;
        QSet<QString> visited;
        std::function<void(const QString&)> collect = [&](const QString& setName) {
            if (setName.isEmpty() || visited.contains(setName)) return;
            visited.insert(setName);
            QJsonValue membersV = ask("sets", QJsonObject{{"query", true}, {"args", QJsonArray{setName}}});
            QStringList direct;
            if (membersV.isArray())
                for (const QJsonValue& v : membersV.toArray()) direct << v.toString();
            else if (membersV.isString())
                direct << membersV.toString();
            for (const QString& m : direct) {
                if (m.contains('.')) { members << m; continue; }
                const QJsonValue txt = ask("sets", QJsonObject{{"query", true}, {"queried", QJsonArray{"text"}}, {"args", QJsonArray{m}}});
                if (txt.toString() == "customChannelSet") collect(m);
            }
        };
        collect(name);
        DopeChannelSetData s;
        s.id = name;
        s.name = name;
        const QJsonValue ci = ask("sets", QJsonObject{{"query", true}, {"queried", QJsonArray{"channelSetColorIndex"}}, {"args", QJsonArray{name}}});
        s.colorIndex = ci.isDouble() ? ci.toInt() : 0;
        if (s.colorIndex < 0) {
            const QJsonValue rgb = ask("sets", QJsonObject{{"query", true}, {"queried", QJsonArray{"channelSetColor"}}, {"args", QJsonArray{name}}});
            if (rgb.isArray() && rgb.toArray().size() >= 3) {
                const auto a = rgb.toArray();
                s.color = QColor::fromRgbF(qBound(0.0, a[0].toDouble(0.5), 1.0), qBound(0.0, a[1].toDouble(0.5), 1.0), qBound(0.0, a[2].toDouble(0.5), 1.0));
            } else {
                s.color = set_palette(sets_.size());
            }
        } else {
            s.color = set_palette(s.colorIndex);
        }
        for (const QString& m : members) {
            if (m.contains('.')) {
                const QString curve = plug_to_curve.value(m);
                if (!curve.isEmpty()) s.curves.insert(curve);
            }
        }
        sets_.append(s);
    };
    for (const QString& name : channel_set_names()) add_set(name);
}

QStringList DopeSheet::channel_set_names() const {
    QStringList out;
    const QJsonValue setsV = ask("listSets", QJsonObject{});
    if (!setsV.isArray()) return out;
    for (const QJsonValue& v : setsV.toArray()) {
        const QString name = v.toString();
        if (name.isEmpty()) continue;
        const QJsonValue text = ask("sets", QJsonObject{{"query", true}, {"queried", QJsonArray{"text"}}, {"args", QJsonArray{name}}});
        if (text.toString() == "customChannelSet") out << name;
    }
    return out;
}

QStringList DopeSheet::channel_set_plugs(const QString& id) const {
    QStringList out;
    const QJsonValue membersV = ask("sets", QJsonObject{{"query", true}, {"args", QJsonArray{id}}});
    if (membersV.isArray())
        for (const QJsonValue& v : membersV.toArray()) out << v.toString();
    else if (membersV.isString())
        out << membersV.toString();
    return out;
}

void DopeSheet::create_channel_set(const QSet<QString>& curves) {
    begin_undo();
    const QJsonValue made = exec_quiet("sets", QJsonObject{{"empty", true}, {"name", "channelSet#"}, {"text", "customChannelSet"}});
    const QString id = made.toString();
    if (id.isEmpty()) {
        end_undo();
        log("Dope Sheet: could not create a channel set");
        return;
    }
    exec_quiet("sets", QJsonObject{{"edit", true}, {"channelSetColorIndex", sets_.size() % 6}, {"args", QJsonArray{id}}});
    add_to_channel_set(id, curves, true);
    end_undo();
    refresh();
    if (outliner_ && sets_.size()) {
        // Edit the name of the set just made, which is the last one listed.
        outliner_->edit_set_name(id);
    }
}

void DopeSheet::delete_channel_set(const QString& id) {
    if (id.isEmpty()) return;
    suppress_scene_refresh_ = true;
    exec_quiet("delete", QJsonObject{{"args", QJsonArray{id}}});
    suppress_scene_refresh_ = false;
    collapsed_sets_.remove(id);
    refresh();
}

void DopeSheet::add_to_channel_set(const QString& id, const QSet<QString>& curves, bool add) {
    if (id.isEmpty()) return;
    QJsonArray plugs;
    QSet<QString> seen;
    for (const DopeObjectData& o : objects_) {
        for (const DopeCurveData& c : o.curves) {
            if (!curves.contains(c.curve) || c.plug.isEmpty() || seen.contains(c.plug)) continue;
            seen.insert(c.plug);
            plugs.append(c.plug);
        }
    }
    if (plugs.isEmpty()) return;
    suppress_scene_refresh_ = true;
    const QJsonValue r = exec_quiet("sets", QJsonObject{{add ? "addElement" : "remove", id}, {"args", plugs}});
    if (r.isUndefined()) log(QString("Dope Sheet: could not %1 channel set %2").arg(add ? "add to" : "remove from", id));
    suppress_scene_refresh_ = false;
}

void DopeSheet::reset_channel_set_colors() {
    const QStringList names = channel_set_names();
    suppress_scene_refresh_ = true;
    begin_undo();
    for (int i = 0; i < names.size(); ++i)
        exec_quiet("sets", QJsonObject{{"edit", true}, {"channelSetColorIndex", i % 6}, {"args", QJsonArray{names.at(i)}}});
    end_undo();
    suppress_scene_refresh_ = false;
    refresh();
}

void DopeSheet::export_channel_sets(bool all) {
    QStringList wanted;
    if (all) {
        wanted = channel_set_names();
    } else {
        for (const DopeRow& r : rows_)
            if (selected_rows_.contains(r.key) && r.kind == DopeRow::Kind::ChannelSetRow) wanted << r.path;
    }
    if (wanted.isEmpty()) return;
    const QString file = QFileDialog::getSaveFileName(this, "Export Channel Sets", QString(), "JSON Files (*.json)");
    if (file.isEmpty()) return;
    QJsonArray data;
    for (const QString& name : wanted) {
        const QJsonValue ciV = ask("sets", QJsonObject{{"query", true}, {"queried", QJsonArray{"channelSetColorIndex"}}, {"args", QJsonArray{name}}});
        const int ci = ciV.isDouble() ? ciV.toInt() : 0;
        QJsonObject entry{{"name", name}};
        if (ci == -1) {
            const QJsonValue rgb = ask("sets", QJsonObject{{"query", true}, {"queried", QJsonArray{"channelSetColor"}}, {"args", QJsonArray{name}}});
            entry["colorRGB"] = rgb.isArray() ? rgb : QJsonArray{0.5, 0.5, 0.5};
        } else {
            entry["colorIndex"] = ci;
        }
        QJsonArray members;
        for (const QString& m : channel_set_plugs(name)) members.append(m);
        entry["members"] = members;
        data.append(entry);
    }
    QFile f(file);
    if (!f.open(QIODevice::WriteOnly | QIODevice::Truncate)) return;
    f.write(QJsonDocument(data).toJson(QJsonDocument::Indented));
    f.write("\n");
}

void DopeSheet::import_channel_sets() {
    const QString file = QFileDialog::getOpenFileName(this, "Import Channel Sets", QString(), "JSON Files (*.json)");
    if (file.isEmpty()) return;
    QFile f(file);
    if (!f.open(QIODevice::ReadOnly)) return;
    QJsonParseError err;
    const QJsonDocument doc = QJsonDocument::fromJson(f.readAll(), &err);
    if (err.error != QJsonParseError::NoError || !doc.isArray()) return;
    QHash<QString, QString> renamed;
    QVector<QPair<QJsonObject, QString>> imported;
    suppress_scene_refresh_ = true;
    begin_undo();
    // Create every set first so nested sets and renamed collisions resolve to the imported objects, whatever order
    // they appear in the file or which names already exist in the scene.
    for (const QJsonValue& sv : doc.array()) {
        const QJsonObject so = sv.toObject();
        const QString name = so["name"].toString();
        const QJsonValue made = exec_quiet("sets", QJsonObject{{"empty", true}, {"name", name.isEmpty() ? "channelSet#" : name}, {"text", "customChannelSet"}});
        const QString madeId = made.toString();
        if (madeId.isEmpty()) continue;
        if (!name.isEmpty()) renamed.insert(name, madeId);
        imported.append({so, madeId});
        if (so.contains("colorIndex"))
            exec_quiet("sets", QJsonObject{{"edit", true}, {"channelSetColorIndex", so["colorIndex"].toInt(0)}, {"args", QJsonArray{madeId}}});
        else if (so.contains("colorRGB")) {
            const QJsonArray rgb = so["colorRGB"].toArray();
            if (rgb.size() >= 3)
                exec_quiet("sets", QJsonObject{{"edit", true}, {"channelSetColorIndex", -1}, {"channelSetColor", QJsonArray{rgb[0].toDouble(0.5), rgb[1].toDouble(0.5), rgb[2].toDouble(0.5)}}, {"args", QJsonArray{madeId}}});
        }
    }
    for (const auto& entry : imported) {
        const QJsonObject& so = entry.first;
        const QString& madeId = entry.second;
        const QString name = so["name"].toString();
        bool ok = true;
        for (const QJsonValue& mv : so["members"].toArray()) {
            QString m = mv.toString();
            if (renamed.contains(m)) m = renamed.value(m);
            const QJsonValue r = exec_quiet("sets", QJsonObject{{"addElement", madeId}, {"args", QJsonArray{m}}});
            if (r.isUndefined()) { ok = false; break; }
        }
        if (!ok) {
            exec_quiet("delete", QJsonObject{{"args", QJsonArray{madeId}}});
            log(QString("Dope Sheet: channel set %1 could not be imported: missing member").arg(name));
        }
    }
    end_undo();
    suppress_scene_refresh_ = false;
    refresh();
}

void DopeSheet::rebuild_rows() {
    if (!outliner_ || !canvas_) return;
    rows_.clear();
    const auto order = object_order();
    auto clip_suffix_names = [&](const QStringList& names) -> QString {
        if (!clip_mode_ || clip_selected_count_ <= 1 || names.isEmpty()) return {};
        return " [" + names.join(", ") + "]";
    };
    QVector<const DopeCurveData*> displayed;
    for (const DopeObjectData* op : order) {
        const DopeObjectData& o = *op;
        if (!object_matches_filters(o) || hidden_objects_.contains(object_key(o))) continue;
        for (const DopeCurveData* c : display_curves(o)) displayed.append(c);
    }
    QStringList displayedCurves;
    for (const DopeCurveData* c : displayed) displayedCurves << c->curve;

    auto make_header = [&](const QString& key, const QString& label, DopeRow::Kind kind, bool expanded) {
        DopeRow r;
        r.kind = kind;
        r.key = key;
        r.label = label;
        r.attrsExpanded = expanded;
        rows_.append(r);
    };
    auto make_summary = [&](const QString& key, const QString& label, DopeRow::Kind kind, const QStringList& curves) {
        DopeRow r;
        r.kind = kind;
        r.key = key;
        r.label = label;
        r.color = kSummaryColor;
        r.data = true;
        r.bold = true;
        r.depth = 0;
        r.textX = 50;
        r.curves = curves;
        rows_.append(r);
    };

    if (show_scene_summary_) make_summary("sceneSummary", "Scene Summary", DopeRow::Kind::SceneSummary, displayedCurves);
    if (show_summary_) {
        QStringList cs;
        for (const DopeCurveData* c : displayed) cs << c->curve;
        DopeRow sr;
        sr.kind = DopeRow::Kind::Summary;
        sr.key = "summary";
        sr.label = "Dope Sheet Summary";
        sr.color = kSummaryColor;
        sr.data = true;
        sr.bold = true;
        sr.textX = 50;
        sr.curves = cs;
        sr.attrsExpanded = summary_expanded_;
        rows_.append(sr);
        if (summary_expanded_) {
            // The expanded summary groups channels by their compound attribute, as the reference does.
            QMap<QString, QStringList> groupCurves;
            for (const DopeCurveData* c : displayed) {
                QString group = c->attrName;
                if (group.startsWith("translate")) group = "translate";
                else if (group.startsWith("rotate")) group = "rotate";
                else if (group.startsWith("scale")) group = "scale";
                else if (group == "visibility") group = "visibility";
                groupCurves[group].append(c->curve);
            }
            QStringList orderKeys;
            for (const QString& k : {"visibility", "translate", "rotate", "scale"})
                if (groupCurves.contains(k)) orderKeys << k;
            for (auto it = groupCurves.begin(); it != groupCurves.end(); ++it)
                if (!orderKeys.contains(it.key())) orderKeys << it.key();
            for (const QString& gkey : orderKeys) {
                const QStringList curves = groupCurves.value(gkey);
                QList<QPair<QString, QStringList>> children;
                for (const DopeCurveData* c : displayed) {
                    if (!curves.contains(c->curve)) continue;
                    const QString lab = channel_label(*c) + clip_suffix_names(c->clipNames);
                    bool found = false;
                    for (auto& child : children) {
                        if (child.first == lab) { child.second << c->curve; found = true; break; }
                    }
                    if (!found) children.append({lab, QStringList{c->curve}});
                }
                DopeRow gr;
                gr.kind = DopeRow::Kind::SummaryGroup;
                gr.key = "sg:" + gkey;
                gr.label = humanize_channel(gkey);
                gr.path = gkey;
                gr.color = kSummaryColor;
                gr.data = true;
                gr.bold = true;
                gr.textX = 80;
                gr.curves = curves;
                gr.hasAttrs = children.size() > 1;
                gr.attrsExpanded = !collapsed_summary_groups_.contains(gkey);
                rows_.append(gr);
                if (!gr.hasAttrs || !gr.attrsExpanded) continue;
                for (int ci = 0; ci < children.size(); ++ci) {
                    DopeRow cr;
                    cr.kind = DopeRow::Kind::SummaryGroup;
                    cr.key = "sgc:" + gkey + ":" + QString::number(ci);
                    cr.label = children.at(ci).first;
                    cr.path = gkey;
                    cr.color = kSummaryColor;
                    cr.data = true;
                    cr.bold = false;
                    cr.italic = true;
                    cr.textX = 105;
                    cr.curves = children.at(ci).second;
                    rows_.append(cr);
                }
            }
        }
    }
    if (show_channel_sets_) {
        make_header("sets", "Channel Sets", DopeRow::Kind::ChannelSetsHeader, channel_sets_expanded_);
        if (channel_sets_expanded_) {
            for (const DopeChannelSetData& s : sets_) {
                DopeRow row;
                row.kind = DopeRow::Kind::ChannelSetRow;
                row.key = "set:" + s.id;
                row.label = s.name;
                row.path = s.id;
                row.color = s.color;
                row.depth = 1;
                row.data = true;
                row.attrsExpanded = !collapsed_sets_.contains(s.id);
                row.textX = 49;
                for (const DopeCurveData* c : displayed)
                    if (s.curves.contains(c->curve)) row.curves << c->curve;
                rows_.append(row);
                if (collapsed_sets_.contains(s.id) || !display_checks_.contains("setMembers")) continue;
                for (const DopeObjectData* op : order) {
                    const DopeObjectData& o = *op;
                    const QString okey = object_key(o);
                    if (!object_matches_filters(o) || hidden_objects_.contains(okey)) continue;
                    QStringList member;
                    QVector<const DopeCurveData*> memberCurves;
                    for (const DopeCurveData* c : display_curves(o)) {
                        if (!s.curves.contains(c->curve)) continue;
                        member << c->curve;
                        memberCurves.append(c);
                    }
                    if (member.isEmpty()) continue;
                    DopeRow so;
                    so.kind = DopeRow::Kind::ChannelSetObject;
                    so.key = "setobj:" + s.id + ":" + okey;
                    so.label = object_label(o);
                    so.path = okey;
                    so.node = o.path;
                    so.color = s.color;
                    so.depth = 2;
                    so.data = true;
                    so.textX = 68;
                    so.curves = member;
                    for (const DopeCurveData* c : memberCurves) {
                        so.locked = so.locked || c->locked;
                        so.muted = so.muted || c->muted;
                    }
                    rows_.append(so);
                    for (const DopeCurveData* c : memberCurves) {
                        DopeRow sc;
                        sc.kind = DopeRow::Kind::ChannelSetChannel;
                        sc.key = "setch:" + s.id + ":" + c->curve;
                        sc.label = channel_label(*c) + clip_suffix_names(c->clipNames);
                        sc.node = o.path;
                        sc.path = okey;
                        sc.plug = c->plug;
                        sc.attrName = c->attrName;
                        sc.color = s.color;
                        sc.depth = 3;
                        sc.data = true;
                        sc.channel = true;
                        sc.italic = true;
                        sc.textX = 105;
                        sc.locked = c->locked;
                        sc.muted = c->muted;
                        sc.curves << c->curve;
                        rows_.append(sc);
                    }
                }
            }
        }
    }
    make_header("objects", "Object Selection", DopeRow::Kind::ObjectSelectionHeader, object_section_expanded_);
    if (object_section_expanded_) {
        for (const DopeObjectData* op : order) {
            const DopeObjectData& o = *op;
            const QString okey = object_key(o);
            if (!object_matches_filters(o) || hidden_objects_.contains(okey)) continue;
            const auto curves = display_curves(o);
            DopeRow orow;
            orow.kind = DopeRow::Kind::ObjectRow;
            orow.key = "obj:" + okey;
            orow.label = object_label(o);
            orow.path = okey;
            orow.node = o.path;
            orow.color = kObjectColor;
            orow.depth = 1;
            orow.data = true;
            orow.textX = 75;
            orow.hasAttrs = true;
            orow.attrsExpanded = !collapsed_attrs_.contains(okey);
            orow.hasShapes = !o.animatedShapes.isEmpty();
            orow.shapesExpanded = expanded_shapes_.contains(okey);
            for (const DopeCurveData* c : curves) {
                orow.curves << c->curve;
                orow.locked = orow.locked || c->locked;
                orow.muted = orow.muted || c->muted;
            }
            rows_.append(orow);
            if (orow.attrsExpanded && display_checks_.contains("attributes")) {
                for (const DopeCurveData* c : curves) {
                    DopeRow cr;
                    cr.kind = DopeRow::Kind::ChannelRow;
                    cr.key = "ch:" + okey + ":" + c->curve;
                    cr.label = channel_label(*c) + clip_suffix_names(c->clipNames);
                    cr.node = o.path;
                    cr.path = okey;
                    cr.plug = c->plug;
                    cr.attrName = c->attrName;
                    cr.color = kObjectColor;
                    cr.depth = 2;
                    cr.data = true;
                    cr.channel = true;
                    cr.italic = true;
                    cr.textX = 105;
                    cr.locked = c->locked;
                    cr.muted = c->muted;
                    cr.curves << c->curve;
                    rows_.append(cr);
                }
            }
            if (orow.shapesExpanded && show_shapes_ && animated_shapes_ != 2) {
                QStringList shapes = o.animatedShapes;
                if (animated_shapes_ == 1 && shapes.size() > 1) shapes = shapes.mid(0, 1);
                for (const QString& sp : shapes) {
                    DopeRow sr;
                    sr.kind = DopeRow::Kind::ShapeRow;
                    sr.key = "shape:" + okey + ":" + sp;
                    sr.label = shape_name(sp);
                    sr.path = okey + "::" + sp;
                    sr.node = o.path;
                    sr.color = kObjectColor;
                    sr.depth = 3;
                    sr.italic = true;
                    sr.textX = 105;
                    const auto sc = o.shapeCurves.value(sp);
                    for (const DopeCurveData& c : sc) {
                        sr.curves << c.curve;
                        sr.locked = sr.locked || c.locked;
                        sr.muted = sr.muted || c.muted;
                    }
                    sr.data = !sr.curves.isEmpty();
                    rows_.append(sr);
                }
            }
        }
    }

    QSet<QString> liveRows;
    for (const DopeRow& r : rows_) liveRows.insert(r.key);
    QSet<QString> pruned;
    for (const QString& k : selected_rows_) if (liveRows.contains(k)) pruned.insert(k);
    selected_rows_ = pruned;
    if (!row_anchor_key_.isEmpty() && !liveRows.contains(row_anchor_key_)) {
        row_anchor_key_.clear();
        shift_adds_range_ = false;
        shift_range_base_.clear();
    }

    outliner_->set_rows(rows_);
    outliner_->set_selected_rows(selected_rows_);
    outliner_->set_active_curves(selected_key_curves());
    canvas_->set_selected_rows(selected_rows_);
    QSet<QString> lockedCurves;
    for (const DopeObjectData& o : objects_) {
        for (const DopeCurveData& c : o.curves)
            if (c.locked) lockedCurves.insert(c.curve);
        for (const auto& sc : o.shapeCurves)
            for (const DopeCurveData& c : sc)
                if (c.locked) lockedCurves.insert(c.curve);
    }
    canvas_->set_locked_curves(lockedCurves);
    canvas_->set_data(rows_, keys_, time_);
    update_fields();
    update_toolbar_state();
}

void DopeSheet::update_visibility() {
    if (!outliner_ || !canvas_) return;
    outliner_->set_active_curves(selected_key_curves());
    outliner_->set_selected_rows(selected_rows_);
    canvas_->set_selected_rows(selected_rows_);
    outliner_->update();
    canvas_->update();
}

void DopeSheet::update_fields() {
    if (!frame_field_ || !value_field_ || !canvas_) return;
    auto keys = canvas_->selected_keys();
    if (keys.isEmpty()) {
        frame_field_->clear();
        value_field_->clear();
        frame_field_->setModified(false);
        value_field_->setModified(false);
        return;
    }
    double bestT = -1e300;
    double bestV = 0;
    bool found = false;
    for (const auto& s : keys) {
        const auto& list = keys_.value(s.first);
        for (const DopeKey& k : list) {
            if (std::abs(k.t - s.second) > 1e-6) continue;
            if (!found || k.t > bestT) {
                bestT = k.t;
                bestV = k.v;
                found = true;
            }
        }
    }
    if (!found) {
        frame_field_->clear();
        value_field_->clear();
        frame_field_->setModified(false);
        value_field_->setModified(false);
        return;
    }
    if (!frame_field_->hasFocus()) {
        frame_field_->setText(format_number(bestT));
        frame_field_->setModified(false);
    }
    if (!value_field_->hasFocus()) {
        QString vt = QString::number(bestV, 'f', 3);
        while (vt.contains('.') && (vt.endsWith('0') || vt.endsWith('.'))) {
            if (vt.endsWith('.')) { vt.chop(1); break; }
            vt.chop(1);
        }
        if (vt == "-0") vt = "0";
        value_field_->setText(vt);
        value_field_->setModified(false);
    }
}

void DopeSheet::update_toolbar_state() {
    if (!canvas_) return;
    const QString tool = DopeCanvas::tool();
    if (act_.select_tool) { QSignalBlocker b(act_.select_tool); act_.select_tool->setChecked(tool == "select" || tool == "select_keys"); }
    if (act_.move_tool) { QSignalBlocker b(act_.move_tool); act_.move_tool->setChecked(tool == "move"); }
    if (act_.scale_tool) { QSignalBlocker b(act_.scale_tool); act_.scale_tool->setChecked(tool == "scale"); }
    if (act_.insert_tool) { QSignalBlocker b(act_.insert_tool); act_.insert_tool->setChecked(tool == "insert" || tool == "set"); }
    if (act_.autoload_btn) { QSignalBlocker b(act_.autoload_btn); act_.autoload_btn->setChecked(auto_load_); }
    if (act_.auto_load) { QSignalBlocker b(act_.auto_load); act_.auto_load->setChecked(auto_load_); }
    if (act_.load_btn) act_.load_btn->setEnabled(!auto_load_);
    if (act_.load_selected) act_.load_selected->setEnabled(!auto_load_);
    if (act_.add_selected) act_.add_selected->setEnabled(!auto_load_);
    if (act_.hierarchy_below) { QSignalBlocker b(act_.hierarchy_below); act_.hierarchy_below->setChecked(hierarchy_below_); }
    if (act_.invert_shown) {
        QSignalBlocker b(act_.invert_shown);
        act_.invert_shown->setChecked(invert_shown_);
        act_.invert_shown->setEnabled(!show_obj_filters_.isEmpty() || !show_attr_filters_.isEmpty());
    }
    if (act_.show_key_values) { QSignalBlocker b(act_.show_key_values); act_.show_key_values->setChecked(show_key_values_); }
    if (act_.auto_frame) { QSignalBlocker b(act_.auto_frame); act_.auto_frame->setChecked(auto_frame_); }
    if (act_.scene_summary) { QSignalBlocker b(act_.scene_summary); act_.scene_summary->setChecked(show_scene_summary_); }
    if (act_.dope_summary) { QSignalBlocker b(act_.dope_summary); act_.dope_summary->setChecked(show_summary_); }
    if (act_.channel_sets) { QSignalBlocker b(act_.channel_sets); act_.channel_sets->setChecked(show_channel_sets_); }
}

void DopeSheet::apply_row_selection_to_keys() {
    QSet<QPair<QString, double>> keys;
    for (const DopeRow& r : rows_) {
        if (!selected_rows_.contains(r.key) || !r.data) continue;
        for (const QString& c : r.curves)
            for (const DopeKey& k : keys_.value(c)) keys.insert({c, k.t});
    }
    syncing_selection_ = true;
    canvas_->set_selected_keys(keys, false);
    syncing_selection_ = false;
    outliner_->set_selected_rows(selected_rows_);
    outliner_->set_active_curves(selected_key_curves());
    canvas_->set_selected_rows(selected_rows_);
    update_fields();
    set_scene_key_selection();
    update_visibility();
}

void DopeSheet::on_row_clicked(int row, Qt::KeyboardModifiers mods, DopePart part) {
    if (row < 0 || row >= rows_.size()) return;
    const DopeRow r = rows_[row];
    if (part == DopePart::Plus) {
        emit outliner_->plusClicked();
        return;
    }
    if (is_section_header_kind(r.kind)) {
        // Section headers only collapse and expand; they take no part in row selection.
        if (part == DopePart::SummaryToggle || part == DopePart::HeaderToggle || part == DopePart::Body) {
            if (r.kind == DopeRow::Kind::ChannelSetsHeader) channel_sets_expanded_ = !channel_sets_expanded_;
            else if (r.kind == DopeRow::Kind::ObjectSelectionHeader) object_section_expanded_ = !object_section_expanded_;
            else if (r.kind == DopeRow::Kind::Summary) summary_expanded_ = !summary_expanded_;
            rebuild_rows();
        }
        return;
    }
    if (part == DopePart::HeaderToggle) {
        if (r.kind == DopeRow::Kind::SummaryGroup) {
            if (collapsed_summary_groups_.contains(r.path)) collapsed_summary_groups_.remove(r.path);
            else collapsed_summary_groups_.insert(r.path);
            rebuild_rows();
        } else if (r.kind == DopeRow::Kind::ChannelSetRow) {
            if (collapsed_sets_.contains(r.path)) collapsed_sets_.remove(r.path);
            else collapsed_sets_.insert(r.path);
            rebuild_rows();
        }
        return;
    }
    if (part == DopePart::SummaryToggle) {
        summary_expanded_ = !summary_expanded_;
        rebuild_rows();
        return;
    }
    if (part == DopePart::AttrToggle) {
        if (collapsed_attrs_.contains(r.path)) collapsed_attrs_.remove(r.path);
        else collapsed_attrs_.insert(r.path);
        rebuild_rows();
        return;
    }
    if (part == DopePart::ShapeToggle) {
        if (expanded_shapes_.contains(r.path)) expanded_shapes_.remove(r.path);
        else expanded_shapes_.insert(r.path);
        rebuild_rows();
        return;
    }
    if (part == DopePart::Lock || part == DopePart::Mute) {
        if (clip_mode_) return;
        QJsonArray plugs;
        bool allOn = true;
        bool any = false;
        if (r.kind == DopeRow::Kind::ChannelRow || r.kind == DopeRow::Kind::ChannelSetChannel) {
            if (!r.plug.isEmpty()) plugs.append(r.plug);
            allOn = part == DopePart::Lock ? r.locked : r.muted;
            any = !plugs.isEmpty();
        } else {
            for (const DopeObjectData& o : objects_) {
                if ((r.kind == DopeRow::Kind::ObjectRow || r.kind == DopeRow::Kind::ChannelSetObject) && object_key(o) != r.path) continue;
                for (const DopeCurveData& c : o.curves) {
                    if (!r.curves.contains(c.curve) || c.plug.isEmpty()) continue;
                    plugs.append(c.plug);
                    any = true;
                    bool on = part == DopePart::Lock ? c.locked : c.muted;
                    allOn = allOn && on;
                }
            }
        }
        if (!any) return;
        const bool desired = !allOn;
        suppress_scene_refresh_ = true;
        begin_undo();
        for (const QJsonValue& pv : plugs) {
            if (part == DopePart::Lock) {
                exec("setAttr", QJsonObject{{"args", QJsonArray{pv.toString()}}, {"lock", desired}});
            } else {
                QJsonObject call{{"args", QJsonArray{pv.toString()}}};
                if (!desired) call["disable"] = true;
                exec("muteChannel", call);
            }
        }
        end_undo();
        suppress_scene_refresh_ = false;
        refresh();
        return;
    }
    if (part != DopePart::Body) return;
    if (r.key.isEmpty() || is_section_header_kind(r.kind)) return;
    const RowSection sec = row_section(rows_, row);
    if (!sec.valid) return;
    selection_drag_base_ = selected_rows_;
    select_row_click(row, mods);
    apply_row_selection_to_keys();
}

int DopeSheet::anchor_row() const {
    if (row_anchor_key_.isEmpty()) return -1;
    for (int i = 0; i < rows_.size(); ++i)
        if (rows_[i].key == row_anchor_key_ && !is_section_header_kind(rows_[i].kind)) return i;
    return -1;
}

QSet<QString> DopeSheet::row_run(int a, int b) const {
    QSet<QString> out;
    if (rows_.isEmpty()) return out;
    a = qBound(0, a, rows_.size() - 1);
    b = qBound(0, b, rows_.size() - 1);
    const int lo = qMin(a, b), hi = qMax(a, b);
    // A run stays inside the section it starts in; section headers are never part of it.
    RowSection sec = row_section(rows_, lo);
    if (!sec.valid) sec = row_section(rows_, hi);
    if (!sec.valid) return out;
    for (int i = qMax(lo, sec.first); i <= qMin(hi, sec.last); ++i)
        if (!is_section_header_kind(rows_[i].kind) && !rows_[i].key.isEmpty()) out.insert(rows_[i].key);
    return out;
}

void DopeSheet::select_row_click(int row, Qt::KeyboardModifiers mods) {
    if (row < 0 || row >= rows_.size()) return;
    const DopeRow& r = rows_[row];
    if (r.key.isEmpty() || is_section_header_kind(r.kind)) return;
    const QSet<QString> before = selected_rows_;
    const QSet<QString> picked{r.key};
    const bool shift = mods & Qt::ShiftModifier;
    const bool ctrl = mods & Qt::ControlModifier;
    if (shift) {
        const int a = anchor_row();
        const RowSection sec = row_section(rows_, row);
        const RowSection asec = a >= 0 ? row_section(rows_, a) : RowSection{};
        if (a >= 0 && sec.valid && asec.valid && sec.header == asec.header) {
            const QSet<QString> run = row_run(qMin(a, row), qMax(a, row));
            if (shift_adds_range_) {
                selected_rows_ = shift_range_base_;
                selected_rows_ += run;
            } else if (ctrl) {
                selected_rows_ += run;
            } else {
                selected_rows_ = run;
            }
        } else if (ctrl) {
            selected_rows_ += picked;
        } else {
            selected_rows_ = picked;
            row_anchor_key_ = r.key;
            shift_adds_range_ = false;
            shift_range_base_.clear();
        }
    } else if (ctrl) {
        if (selected_rows_.contains(r.key)) selected_rows_.remove(r.key);
        else selected_rows_.insert(r.key);
        row_anchor_key_ = r.key;
        shift_adds_range_ = true;
        shift_range_base_ = selected_rows_;
    } else {
        selected_rows_ = picked;
        row_anchor_key_ = r.key;
        shift_adds_range_ = false;
        shift_range_base_.clear();
    }
    if (selected_rows_ != before) update_visibility();
}

void DopeSheet::on_rows_dragged(int origin_row, int current_row, Qt::KeyboardModifiers mods) {
    if (origin_row < 0 || origin_row >= rows_.size()) return;
    const RowSection sec = row_section(rows_, origin_row);
    if (!sec.valid) return;
    const int current = qBound(sec.first, current_row, sec.last);
    const bool shift = mods & Qt::ShiftModifier;
    const bool ctrl = mods & Qt::ControlModifier;
    QSet<QString> result;
    if (ctrl && !shift) {
        result = selection_drag_base_;
        const QSet<QString> run = row_run(qMin(origin_row, current), qMax(origin_row, current));
        for (const QString& key : run) {
            if (result.contains(key)) result.remove(key);
            else result.insert(key);
        }
    } else if (shift) {
        int a = anchor_row();
        RowSection asec = a >= 0 ? row_section(rows_, a) : RowSection{};
        if (a < 0 || !asec.valid || asec.header != sec.header) a = origin_row;
        const QSet<QString> run = row_run(qMin(a, current), qMax(a, current));
        if (shift_adds_range_) {
            result = shift_range_base_;
            result += run;
        } else if (ctrl) {
            result = selection_drag_base_;
            result += run;
        } else {
            result = run;
        }
    } else {
        result = row_run(qMin(origin_row, current), qMax(origin_row, current));
    }
    if (result != selected_rows_) {
        selected_rows_ = result;
        apply_row_selection_to_keys();
    }
}

void DopeSheet::edit_cut(bool options) {
    if (!sync_selection()) return;
    if (clip_mode_) {
        QJsonArray refs;
        for (const auto& r : selected_refs()) refs.append(QJsonArray{r.first, r.second});
        if (refs.isEmpty()) return;
        suppress_scene_refresh_ = true;
        exec("clipKeys", QJsonObject{{"keys", refs}, {"cut", true}});
        suppress_scene_refresh_ = false;
        refresh();
        return;
    }
    QString option = "keys";
    if (options) {
        QDialog d(this);
        d.setWindowTitle("Cut Keys Options");
        auto* lay = new QVBoxLayout(&d);
        auto* form = new QFormLayout;
        auto* combo = new QComboBox(&d);
        combo->addItems({"keys", "curve", "curveCollapse", "curveConnect", "areaCollapse"});
        form->addRow("Option:", combo);
        lay->addLayout(form);
        auto* buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &d);
        connect(buttons, &QDialogButtonBox::accepted, &d, &QDialog::accept);
        connect(buttons, &QDialogButtonBox::rejected, &d, &QDialog::reject);
        lay->addWidget(buttons);
        if (d.exec() != QDialog::Accepted) return;
        option = combo->currentText();
    }
    QJsonArray args;
    for (const QString& c : target_curves()) args.append(c);
    suppress_scene_refresh_ = true;
    exec("cutKey", QJsonObject{{"args", args}, {"animation", "keys"}, {"option", option}});
    suppress_scene_refresh_ = false;
    refresh();
}

void DopeSheet::edit_copy(bool options) {
    if (!sync_selection()) return;
    if (clip_mode_) {
        QJsonArray refs;
        for (const auto& r : selected_refs()) refs.append(QJsonArray{r.first, r.second});
        if (refs.isEmpty()) return;
        exec("clipKeys", QJsonObject{{"keys", refs}, {"copy", true}});
        return;
    }
    bool independent = false;
    if (options) {
        QDialog d(this);
        d.setWindowTitle("Copy Keys Options");
        auto* lay = new QVBoxLayout(&d);
        auto* check = new QCheckBox("Force independent Euler angles", &d);
        lay->addWidget(check);
        auto* buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &d);
        connect(buttons, &QDialogButtonBox::accepted, &d, &QDialog::accept);
        connect(buttons, &QDialogButtonBox::rejected, &d, &QDialog::reject);
        lay->addWidget(buttons);
        if (d.exec() != QDialog::Accepted) return;
        independent = check->isChecked();
    }
    QJsonArray args;
    for (const QString& c : target_curves()) args.append(c);
    QJsonObject call{{"args", args}, {"selected", true}};
    if (independent) call["forceIndependentEulerAngles"] = true;
    exec("copyKey", call);
}

void DopeSheet::edit_paste(bool options) {
    QJsonArray clipCurves;
    QJsonArray plugs;
    if (clip_mode_) {
        for (const QString& c : target_curves()) clipCurves.append(c);
        if (clipCurves.isEmpty()) return;
    } else {
        plugs = target_plugs();
        if (plugs.isEmpty()) return;
    }
    QString option = "merge";
    double timeOffset = 0.0, valueOffset = 0.0;
    if (options) {
        QDialog d(this);
        d.setWindowTitle("Paste Keys Options");
        auto* lay = new QVBoxLayout(&d);
        auto* form = new QFormLayout;
        auto* combo = new QComboBox(&d);
        combo->addItems({"insert", "replace", "replaceCompletely", "merge", "scaleInsert", "scaleReplace", "scaleMerge", "fitInsert", "fitReplace", "fitMerge"});
        combo->setCurrentText("merge");
        auto* to = new QDoubleSpinBox(&d);
        auto* vo = new QDoubleSpinBox(&d);
        for (QDoubleSpinBox* sb : {to, vo}) { sb->setRange(-100000, 100000); sb->setDecimals(4); sb->setSingleStep(1.0); }
        form->addRow("Option:", combo);
        form->addRow("Time Offset:", to);
        form->addRow("Value Offset:", vo);
        lay->addLayout(form);
        auto* buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &d);
        connect(buttons, &QDialogButtonBox::accepted, &d, &QDialog::accept);
        connect(buttons, &QDialogButtonBox::rejected, &d, &QDialog::reject);
        lay->addWidget(buttons);
        if (d.exec() != QDialog::Accepted) return;
        option = combo->currentText();
        timeOffset = to->value();
        valueOffset = vo->value();
    }
    suppress_scene_refresh_ = true;
    if (clip_mode_) exec("clipKeys", QJsonObject{{"curves", clipCurves}, {"paste", true}, {"option", option}, {"timeOffset", timeOffset}, {"valueOffset", valueOffset}});
    else exec("pasteKey", QJsonObject{{"args", plugs}, {"option", option}, {"timeOffset", timeOffset}, {"valueOffset", valueOffset}});
    suppress_scene_refresh_ = false;
    refresh();
}

void DopeSheet::edit_delete(bool options) {
    if (!sync_selection()) return;
    if (clip_mode_) {
        QJsonArray refs;
        for (const auto& r : selected_refs()) refs.append(QJsonArray{r.first, r.second});
        if (refs.isEmpty()) return;
        suppress_scene_refresh_ = true;
        exec("clipKeys", QJsonObject{{"keys", refs}, {"delete", true}});
        suppress_scene_refresh_ = false;
        refresh();
        return;
    }
    bool keepClipboard = false;
    if (options) {
        QDialog d(this);
        d.setWindowTitle("Delete Keys Options");
        auto* lay = new QVBoxLayout(&d);
        auto* check = new QCheckBox("Copy deleted keys to the clipboard", &d);
        lay->addWidget(check);
        auto* buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &d);
        connect(buttons, &QDialogButtonBox::accepted, &d, &QDialog::accept);
        connect(buttons, &QDialogButtonBox::rejected, &d, &QDialog::reject);
        lay->addWidget(buttons);
        if (d.exec() != QDialog::Accepted) return;
        keepClipboard = check->isChecked();
    }
    QJsonArray args;
    for (const QString& c : target_curves()) args.append(c);
    QJsonObject call{{"args", args}, {"animation", "keys"}};
    if (!keepClipboard) call["clear"] = true;
    suppress_scene_refresh_ = true;
    exec("cutKey", call);
    suppress_scene_refresh_ = false;
    refresh();
}

void DopeSheet::edit_snap(bool options) {
    if (!sync_selection()) return;
    double tm = 1.0, vm = 0.0;
    if (options) {
        QDialog d(this);
        d.setWindowTitle("Snap Keys Options");
        auto* lay = new QVBoxLayout(&d);
        auto* form = new QFormLayout;
        auto* t = new QDoubleSpinBox(&d);
        auto* v = new QDoubleSpinBox(&d);
        t->setRange(0, 100000); t->setDecimals(3); t->setValue(1.0);
        v->setRange(0, 100000); v->setDecimals(3); v->setValue(0.0);
        form->addRow("Time Multiple:", t);
        form->addRow("Value Multiple:", v);
        lay->addLayout(form);
        auto* buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &d);
        connect(buttons, &QDialogButtonBox::accepted, &d, &QDialog::accept);
        connect(buttons, &QDialogButtonBox::rejected, &d, &QDialog::reject);
        lay->addWidget(buttons);
        if (d.exec() != QDialog::Accepted) return;
        tm = t->value();
        vm = v->value();
    }
    QList<QPair<QString, double>> oldSel = canvas_->selected_times();
    QSet<QPair<QString, double>> newSel;
    for (const auto& k : oldSel) newSel.insert({k.first, tm > 0 ? std::round(k.second / tm) * tm : k.second});
    if (clip_mode_) {
        QJsonArray refs;
        for (const auto& k : oldSel) {
            const auto& list = keys_.value(k.first);
            for (int i = 0; i < list.size(); ++i)
                if (std::abs(list[i].t - k.second) < 1e-6) { refs.append(QJsonArray{k.first, i}); break; }
        }
        canvas_->set_selected_keys(newSel, false);
        suppress_scene_refresh_ = true;
        QJsonObject call{{"keys", refs}, {"timeMultiple", tm}};
        if (vm > 0) call["valueMultiple"] = vm;
        exec("clipKeys", call);
        suppress_scene_refresh_ = false;
        refresh();
        return;
    }
    canvas_->set_selected_keys(newSel, false);
    QJsonArray args;
    for (const QString& c : target_curves()) args.append(c);
    QJsonObject call{{"args", args}, {"selected", true}, {"timeMultiple", tm}};
    if (vm > 0) call["valueMultiple"] = vm;
    suppress_scene_refresh_ = true;
    exec("snapKey", call);
    suppress_scene_refresh_ = false;
    refresh();
}

void DopeSheet::build_transformation_tools(QMenu* menu) {
    auto tool_options = [this] {
        mel("ToolSettingsWindow;");
        Host::get()->poke();
    };
    auto add_tool = [&](const QString& label, const QString& iconKind, const QString& tool, bool opt) {
        std::function<void()> fn = [this, tool] {
            DopeCanvas::set_tool(tool);
            if (canvas_) canvas_->setFocus();
            update_toolbar_state();
        };
        QAction* a = opt ? opt_action(menu, label, fn, {}, tool_options) : plain_action(menu, label, fn);
        a->setIcon(dope_icon(iconKind));
        return a;
    };
    add_tool("Select Tool", "select_tool", "select", false);
    add_tool("Select Keys", "select_keys", "select_keys", false);
    add_tool("Insert Keys", "insert_keys", "insert", true);
    add_tool("Move Nearest Picked Key", "move_nearest", "move_nearest", true);
    add_tool("Move Keys Tool", "move_keys", "move", true);
    add_tool("Scale Keys Tool", "scale_keys", "scale", true);
}

void DopeSheet::build_view_menu(QMenu* menu) {
    const bool main = !tool_bar_;
    QAction* a = plain_action(menu, "Frame All", [this] { if (canvas_) canvas_->frame_all(); });
    if (main) { a->setShortcut(QKeySequence("A")); act_.frame_all = a; }
    a = plain_action(menu, "Frame Selection", [this] { if (canvas_) canvas_->frame_selection(); });
    if (main) { a->setShortcut(QKeySequence("F")); }
    a = plain_action(menu, "Frame Playback Range", [this] { refresh_playback_range(); if (canvas_) canvas_->frame_playback_range(); });
    if (main) { a->setShortcut(QKeySequence("G")); act_.frame_playback = a; }
    a = plain_action(menu, "Center Current Time", [this] { if (canvas_) canvas_->center_current_time(); });
    if (main) { a->setShortcut(QKeySequence("T")); act_.center_time = a; }
    menu->addSeparator();
    QAction* keyVals = check_action(menu, "Show Key Values", show_key_values_, [this](bool on) {
        show_key_values_ = on;
        if (canvas_) canvas_->set_show_key_values(on);
        update_toolbar_state();
    });
    if (main) act_.show_key_values = keyVals;
    menu->addSeparator();
    QAction* autoFrame = check_action(menu, "Auto Frame", auto_frame_, [this](bool on) {
        auto_frame_ = on;
        if (on && canvas_) canvas_->frame_all();
        update_toolbar_state();
    });
    if (main) act_.auto_frame = autoFrame;
    menu->addSeparator();
    QAction* sceneSum = check_action(menu, "Scene Summary", show_scene_summary_, [this](bool on) {
        show_scene_summary_ = on;
        rebuild_rows();
    });
    if (main) act_.scene_summary = sceneSum;
    QAction* dopeSum = check_action(menu, "Dope Sheet Summary", show_summary_, [this](bool on) {
        show_summary_ = on;
        rebuild_rows();
    });
    if (main) act_.dope_summary = dopeSum;
    QAction* setsAct = check_action(menu, "Channel Sets", show_channel_sets_, [this](bool on) {
        show_channel_sets_ = on;
        rebuild_rows();
    });
    if (main) act_.channel_sets = setsAct;
}

void DopeSheet::build_channels_menu(QMenu* menu) {
    const bool main = !tool_bar_;
    plain_action(menu, "Mute Channel", [this] { mute_selected(true); });
    plain_action(menu, "Unmute Channel", [this] { mute_selected(false); });
    QAction* lock = plain_action(menu, "Lock Channel", [this] { lock_selected(true); }, "Select a channel to lock");
    QAction* unlock = plain_action(menu, "Unlock Channel", [this] { lock_selected(false); }, "Select a channel to unlock");
    if (main) {
        lock->setShortcut(QKeySequence("H"));
        unlock->setShortcut(QKeySequence("J"));
    }
    opt_action(menu, "Bake Channel", [this] { bake_selected(false); }, "Bake the channels' animation into keys on every frame", [this] { bake_selected(true); });
    menu->addSeparator();
    opt_action(menu, "Offset Keys", [this] { offset_keys_dialog(); }, "Shift the channels' keys in time against each other");
    menu->addSeparator();
    plain_action(menu, "Spreadsheet...", [this] { open_anim_spreadsheet(); }, "Show the first selected curve in the Attribute Editor");
}

void DopeSheet::build_keys_menu(QMenu* menu) {
    auto convert_breakdown = [this](bool on) {
        if (!sync_selection()) return;
        if (clip_mode_) {
            QJsonArray refs;
            for (const auto& r : selected_refs()) refs.append(QJsonArray{r.first, r.second});
            if (refs.isEmpty()) return;
            suppress_scene_refresh_ = true;
            exec_quiet("clipKeys", QJsonObject{{"keys", refs}, {"breakdown", on}});
            suppress_scene_refresh_ = false;
            refresh();
            return;
        }
        QJsonArray args;
        for (const QString& c : target_curves()) args.append(c);
        suppress_scene_refresh_ = true;
        exec_quiet("keyframe", QJsonObject{{"args", args}, {"selected", true}, {"edit", true}, {"breakdown", on}, {"animation", "keys"}});
        suppress_scene_refresh_ = false;
        refresh();
    };
    plain_action(menu, "Convert to Key", [convert_breakdown] { convert_breakdown(false); });
    plain_action(menu, "Convert to Breakdown", [convert_breakdown] { convert_breakdown(true); });
    plain_action(menu, "Add Inbetween", [this] { add_inbetween(1); });
    plain_action(menu, "Remove Inbetween", [this] { add_inbetween(-1); });
    unavailable_action(menu, "Mute Key");
    unavailable_action(menu, "Unmute Key");
    QMenu* removeKey = sub_menu(menu, "Remove Key");
    opt_action(removeKey, "Unsnapped", [this] {
        delete_keys_matching([](const QString&, double t) { return std::abs(t - std::round(t)) > 1e-6; });
    });
    opt_action(removeKey, "Before Current Frame", [this] {
        const double now = time_;
        delete_keys_matching([now](const QString&, double t) { return t < now - 1e-6; });
    });
    opt_action(removeKey, "After Current Frame", [this] {
        const double now = time_;
        delete_keys_matching([now](const QString&, double t) { return t > now + 1e-6; });
    });
    opt_action(removeKey, "Outside Selected Range", [this] {
        if (!canvas_ || canvas_->selected_keys().isEmpty()) return;
        double lo = 1e300, hi = -1e300;
        for (const auto& k : canvas_->selected_keys()) { lo = qMin(lo, k.second); hi = qMax(hi, k.second); }
        delete_keys_matching([lo, hi](const QString&, double t) { return t < lo - 1e-6 || t > hi + 1e-6; });
    });
    opt_action(removeKey, "Ripple Delete", [this] {
        // As the reference does: delete the keys in the selected range [first, last) on the selected curves and
        // slide everything at or after the range's end back to its start.
        if (!canvas_ || canvas_->selected_keys().isEmpty()) return;
        double start = 1e300, end = -1e300;
        QSet<QString> affected;
        for (const auto& k : canvas_->selected_keys()) {
            start = qMin(start, k.second);
            end = qMax(end, k.second);
            affected.insert(k.first);
        }
        if (affected.isEmpty()) return;
        double allLo = 1e300, allHi = -1e300;
        for (const QString& c : affected)
            for (const DopeKey& k : keys_.value(c)) {
                allLo = qMin(allLo, k.t);
                allHi = qMax(allHi, k.t);
            }
        if (allLo >= start - 1e-6 && allHi <= end + 1e-6) {
            log("Dopesheet: Ripple Delete would remove all keys on the selected curves");
            return;
        }
        const bool single = std::abs(end - start) < 1e-6;
        QHash<QString, QVector<bool>> removed;
        QJsonArray refs;
        for (const QString& c : affected) {
            const auto& list = keys_.value(c);
            QVector<bool> gone(list.size(), false);
            for (int i = 0; i < list.size(); ++i) {
                const double t = list[i].t;
                const bool hit = single ? (std::abs(t - start) < 1e-6)
                                        : (t >= start - 1e-6 && t < end - 1e-6);
                if (hit) {
                    gone[i] = true;
                    refs.append(QJsonArray{c, i});
                }
            }
            removed.insert(c, gone);
        }
        if (refs.isEmpty()) return;
        begin_undo();
        suppress_scene_refresh_ = true;
        if (clip_mode_) exec("clipKeys", QJsonObject{{"keys", refs}, {"delete", true}});
        else exec("editKeys", QJsonObject{{"keys", refs}, {"delete", true}});
        if (!single) {
            QJsonArray shiftRefs;
            for (const QString& c : affected) {
                const auto& list = keys_.value(c);
                const auto gone = removed.value(c);
                int idx = 0;
                for (int i = 0; i < list.size(); ++i) {
                    if (gone.value(i)) continue;
                    if (list[i].t >= end - 1e-6) shiftRefs.append(QJsonArray{c, idx});
                    ++idx;
                }
            }
            if (!shiftRefs.isEmpty()) {
                if (clip_mode_) exec("clipKeys", QJsonObject{{"keys", shiftRefs}, {"timeOffset", start - end}});
                else exec("editKeys", QJsonObject{{"keys", shiftRefs}, {"timeOffset", start - end}});
            }
        }
        end_undo();
        suppress_scene_refresh_ = false;
        if (canvas_) canvas_->clear_selection();
        refresh();
    });
    opt_action(removeKey, "Redundant Keys", [this] {
        if (clip_mode_) return;
        QSet<QString> curves = target_curves();
        if (curves.isEmpty()) return;
        QJsonArray args;
        for (const QString& c : curves) args.append(c);
        suppress_scene_refresh_ = true;
        exec("filterCurve", QJsonObject{{"args", args}, {"filter", "simplify"}, {"tolerance", 0.01}, {"timeTolerance", 0.05}});
        suppress_scene_refresh_ = false;
        refresh();
    });
}

void DopeSheet::build_show_contents(QMenu* show) {
    if (!show) return;
    const bool main = !tool_bar_;
    QMenu* objectsMenu = sub_menu(show, "Objects");
    plain_action(objectsMenu, "Clear Below", [this] {
        show_obj_filters_.clear();
        for (QAction* a : show_obj_actions_) { QSignalBlocker b(a); a->setChecked(false); }
        rebuild_rows();
    });
    objectsMenu->addSeparator();
    const QList<QPair<QString, QString>> objKinds{
        {"Asset", "asset"}, {"Geometry", "geometry"}, {"NURBS Objects", "nurbs"}, {"Polygon Objects", "polygon"},
        {"Subdiv Objects", "subdiv"}, {"GPU Cache", "gpuCache"}, {"Cameras", "cameras"}, {"Joints", "joints"},
        {"IkHandles", "ikHandles"}, {"Characters", "characters"}, {"Clips", "clips"}, {"Sets", "sets"}, {"MASH", "mash"}};
    for (const auto& k : objKinds) {
        const QString key = k.second;
        QAction* a = check_action(objectsMenu, k.first, show_obj_filters_.contains(key), [this, key, main](bool on) {
            if (on) show_obj_filters_.insert(key);
            else show_obj_filters_.remove(key);
            if (!main)
                if (QAction* mainAct = show_obj_actions_.value(key)) { QSignalBlocker b(mainAct); mainAct->setChecked(on); }
            rebuild_rows();
        });
        if (main) show_obj_actions_.insert(key, a);
    }
    QMenu* attrsMenu = sub_menu(show, "Attributes");
    plain_action(attrsMenu, "Clear Below", [this] {
        show_attr_filters_.clear();
        for (QAction* a : show_attr_actions_) { QSignalBlocker b(a); a->setChecked(false); }
        rebuild_rows();
    });
    attrsMenu->addSeparator();
    const QList<QPair<QString, QString>> attrKinds{
        {"Hidden", "hidden"}, {"Driven by Anim Curve", "animCurve"}, {"Driven by Expression", "expression"},
        {"Driven by Driven Key", "drivenKey"}, {"Keyable", "keyable"}, {"Scale", "scale"}, {"Rotate", "rotate"},
        {"Translate", "translate"}, {"Scale Rotate Translate", "srt"}, {"User Defined", "userDefined"}, {"Published", "published"}};
    for (const auto& k : attrKinds) {
        const QString key = k.second;
        if (key == "expression" || key == "published") {
            QAction* a = attrsMenu->addAction(k.first);
            a->setCheckable(true);
            a->setEnabled(false);
            a->setToolTip("Not implemented yet");
            if (main) show_attr_actions_.insert(key, a);
            continue;
        }
        QAction* a = check_action(attrsMenu, k.first, show_attr_filters_.contains(key), [this, key, main](bool on) {
            if (on) show_attr_filters_.insert(key);
            else show_attr_filters_.remove(key);
            if (!main)
                if (QAction* mainAct = show_attr_actions_.value(key)) { QSignalBlocker b(mainAct); mainAct->setChecked(on); }
            rebuild_rows();
        });
        if (main) show_attr_actions_.insert(key, a);
    }
    show->addSeparator();
    QAction* invert = check_action(show, "Invert Shown", invert_shown_, [this](bool on) {
        invert_shown_ = on;
        rebuild_rows();
    });
    invert->setEnabled(!show_obj_filters_.isEmpty() || !show_attr_filters_.isEmpty());
    if (main) act_.invert_shown = invert;
    plain_action(show, "Show All", [this] {
        show_obj_filters_.clear();
        show_attr_filters_.clear();
        invert_shown_ = false;
        for (QAction* a : show_obj_actions_) { QSignalBlocker b(a); a->setChecked(false); }
        for (QAction* a : show_attr_actions_) { QSignalBlocker b(a); a->setChecked(false); }
        if (act_.invert_shown) { QSignalBlocker b(act_.invert_shown); act_.invert_shown->setChecked(false); }
        rebuild_rows();
    });
    show->addSeparator();
    unavailable_action(show, "Show Selected Type(s)");
    plain_action(show, "Select Attributes...", [this] {
        QDialog d(this);
        d.setWindowTitle("Select Attributes");
        auto* lay = new QVBoxLayout(&d);
        auto* listWidget = new QListWidget(&d);
        QSet<QString> names;
        for (const DopeObjectData& o : objects_)
            for (const DopeCurveData& c : o.curves) names.insert(c.attrName);
        QStringList sorted = names.values();
        sorted.sort();
        for (const QString& n : sorted) {
            auto* item = new QListWidgetItem(n, listWidget);
            item->setFlags(item->flags() | Qt::ItemIsUserCheckable);
            item->setCheckState(show_attr_filters_.contains("attr:" + n) ? Qt::Checked : Qt::Unchecked);
        }
        lay->addWidget(listWidget);
        auto* buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &d);
        connect(buttons, &QDialogButtonBox::accepted, &d, &QDialog::accept);
        connect(buttons, &QDialogButtonBox::rejected, &d, &QDialog::reject);
        lay->addWidget(buttons);
        if (d.exec() == QDialog::Accepted) {
            show_attr_filters_.clear();
            for (QAction* a : show_attr_actions_) { QSignalBlocker b(a); a->setChecked(false); }
            for (int i = 0; i < listWidget->count(); ++i)
                if (listWidget->item(i)->checkState() == Qt::Checked) show_attr_filters_.insert("attr:" + listWidget->item(i)->text());
            rebuild_rows();
        }
    });
    unavailable_action(show, "Create Entry...");
    unavailable_action(show, "Delete Entry...");
    show->addSeparator();
    check_action(show, "Show Auxiliary Nodes", display_checks_.contains("auxNodes"), [this](bool on) {
        if (on) display_checks_.insert("auxNodes");
        else display_checks_.remove("auxNodes");
    });
    unavailable_action(show, "Auxiliary Nodes...");

}

void DopeSheet::build_menus(QVBoxLayout* v) {
    menu_bar_ = new QMenuBar(this);
    menu_bar_->setObjectName("dopeMenuBar");
    menu_bar_->setFixedHeight(27);
    v->addWidget(menu_bar_);
    auto menu = [this](const QString& title) {
        auto* m = new DopeMenu(title, this);
        menu_bar_->addMenu(m);
        return m;
    };

    // ---------------- Edit ----------------
    QMenu* edit = menu("Edit");
    QAction* undo = plain_action(edit, "Undo", [this] { aztek_undo(); Host::get()->poke(); refresh(); });
    undo->setShortcut(QKeySequence("Ctrl+Z"));
    QAction* redo = plain_action(edit, "Redo", [this] { aztek_redo(); Host::get()->poke(); refresh(); });
    redo->setShortcut(QKeySequence("Ctrl+Y"));
    connect(edit, &QMenu::aboutToShow, this, [undo, redo] {
        QJsonObject s = state();
        undo->setEnabled(s["canUndo"].toBool());
        redo->setEnabled(s["canRedo"].toBool());
    });
    edit->addSeparator();
    opt_action(edit, "Cut", [this] { edit_cut(false); }, {}, [this] { edit_cut(true); });
    opt_action(edit, "Copy", [this] { edit_copy(false); }, {}, [this] { edit_copy(true); });
    opt_action(edit, "Paste", [this] { edit_paste(false); }, {}, [this] { edit_paste(true); });
    opt_action(edit, "Delete", [this] { edit_delete(false); }, {}, [this] { edit_delete(true); });
    opt_action(edit, "Scale", [this] { scale_keys_dialog(); });
    QMenu* transform = sub_menu(edit, "Transformation Tools");
    build_transformation_tools(transform);
    edit->addSeparator();
    opt_action(edit, "Snap", [this] { edit_snap(false); }, {}, [this] { edit_snap(true); });
    plain_action(edit, "Select Unsnapped", [this] { if (canvas_) canvas_->select_unsnapped(); });

    // ---------------- View ----------------
    QMenu* view = menu("View");
    build_view_menu(view);

    // ---------------- Channels ----------------
    QMenu* channels = menu("Channels");
    build_channels_menu(channels);

    // ---------------- Keys ----------------
    QMenu* keys = menu("Keys");
    build_keys_menu(keys);

    // ---------------- List ----------------
    QMenu* list = menu("List");
    QAction* hierarchy = check_action(list, "Hierarchy Below", hierarchy_below_, [this](bool on) {
        hierarchy_below_ = on;
        refresh();
    });
    if (!tool_bar_) act_.hierarchy_below = hierarchy;
    QAction* autoLoad = check_action(list, "Auto Load Selected Objects", auto_load_, [this](bool on) {
        auto_load_ = on;
        if (act_.auto_load) { QSignalBlocker b(act_.auto_load); act_.auto_load->setChecked(on); }
        if (act_.autoload_btn) { QSignalBlocker b(act_.autoload_btn); act_.autoload_btn->setChecked(on); }
        if (!on) {
            loaded_nodes_.clear();
            for (const DopeObjectData& o : objects_) loaded_nodes_ << o.path;
        }
        if (on) refresh();
        update_toolbar_state();
    });
    if (!tool_bar_) act_.auto_load = autoLoad;
    QAction* loadSel = plain_action(list, "Load Selected Objects", [this] {
        loaded_nodes_.clear();
        for (const QJsonValue& v : ask("ls", QJsonObject{{"selection", true}, {"long", true}}).toArray())
            loaded_nodes_ << v.toString();
        auto_load_ = false;
        refresh();
    });
    QAction* addSel = plain_action(list, "Add Selected Objects", [this] {
        auto_load_ = false;
        for (const QJsonValue& v : ask("ls", QJsonObject{{"selection", true}, {"long", true}}).toArray()) {
            const QString s = v.toString();
            if (!loaded_nodes_.contains(s)) loaded_nodes_ << s;
        }
        refresh();
    });
    loadSel->setEnabled(!auto_load_);
    addSel->setEnabled(!auto_load_);
    if (!tool_bar_) { act_.load_selected = loadSel; act_.add_selected = addSel; }
    list->addSeparator();
    QMenu* shapesMenu = sub_menu(list, "Show Animated Shapes");
    QActionGroup* shapeGroup = new QActionGroup(this);
    shapeGroup->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
    const QStringList shapeLabels{"All", "One", "None"};
    for (int i = 0; i < 3; ++i) {
        QAction* a = shapesMenu->addAction(shapeLabels.at(i));
        a->setCheckable(true);
        a->setChecked(i == animated_shapes_);
        shapeGroup->addAction(a);
        connect(a, &QAction::triggered, this, [this, i] {
            animated_shapes_ = i;
            rebuild_rows();
        });
    }

    // ---------------- Show ----------------
    QMenu* show = menu("Show");
    build_show_contents(show);

    // ---------------- Help ----------------
    QMenu* help = menu("Help");
    QAction* search = plain_action(help, "Search", [this] { show_search(); });
    search->setShortcut(QKeySequence("Ctrl+F"));
    unavailable_action(help, "Find Menu");
    QAction* mayaHelp = plain_action(help, "Maya Help", [] { QDesktopServices::openUrl(QUrl("https://srlegrand.github.io/Aztek/")); });
    mayaHelp->setShortcut(QKeySequence("F1"));
    QMenu* whatsNew = sub_menu(help, "What's New");
    plain_action(whatsNew, "List of What's New", [] { QDesktopServices::openUrl(QUrl("https://github.com/srlegrand/Aztek/releases")); });
    unavailable_action(whatsNew, "Highlight What's New", false, true, true);
    help->addSeparator();
    plain_action(help, "Help on Dope Sheet", [] { QDesktopServices::openUrl(QUrl("https://github.com/srlegrand/Aztek/tree/main/docs")); });
    help->addSeparator();
    plain_action(help, "MEL Command Reference", [] { QDesktopServices::openUrl(QUrl("https://github.com/srlegrand/Aztek/blob/main/docs/COMMANDS.md")); });
    plain_action(help, "Python Command Reference", [] { QDesktopServices::openUrl(QUrl("https://github.com/srlegrand/Aztek/blob/main/docs/COMMANDS.md")); });
    unavailable_action(help, "Node and Attribute Reference");
    help->addSeparator();
    plain_action(help, "Maya Home Page", [] { QDesktopServices::openUrl(QUrl("https://srlegrand.github.io/Aztek/")); });
}

void DopeSheet::build_toolbar(QVBoxLayout* v) {
    tool_bar_ = new QToolBar(this);
    tool_bar_->setObjectName("dopeToolbar");
    tool_bar_->setIconSize(QSize(21, 21));
    tool_bar_->setToolButtonStyle(Qt::ToolButtonIconOnly);
    tool_bar_->setMovable(false);
    tool_bar_->setFloatable(false);
    tool_bar_->setFixedHeight(25);
    auto add_icon = [this](const QString& kind, const QString& tip, const QString& name, std::function<void()> fn, bool checkable = false) {
        QAction* a = tool_bar_->addAction(dope_icon(kind), "");
        a->setText(name.isEmpty() ? tip : name);
        a->setToolTip(tip);
        a->setStatusTip(tip);
        a->setCheckable(checkable);
        if (fn) connect(a, &QAction::triggered, this, [fn = std::move(fn)](bool) { fn(); });
        return a;
    };
    auto* lead = new QWidget(tool_bar_);
    lead->setFixedWidth(4);
    tool_bar_->addWidget(lead);
    QActionGroup* tools = new QActionGroup(this);
    tools->setExclusionPolicy(QActionGroup::ExclusionPolicy::ExclusiveOptional);
    auto add_tool = [&](const QString& kind, const QString& tip, const QString& name, const QString& tool) {
        QAction* a = add_icon(kind, tip, name, [this, tool] {
            DopeCanvas::set_tool(tool);
            if (canvas_) canvas_->setFocus();
            update_toolbar_state();
        }, true);
        tools->addAction(a);
        return a;
    };
    act_.select_tool = add_tool("select_tool", "<b>Select Tool</b> (Q)<br><br>Selects keys and channels in the Dope Sheet.", "Select Tool", "select");
    act_.select_tool->setShortcut(QKeySequence("Q"));
    act_.move_tool = add_tool("move_tool", "<b>Move Tool</b> (W)<br><br>Moves selected keys in time.", "Move Tool", "move");
    act_.move_tool->setShortcut(QKeySequence("W"));
    act_.scale_tool = add_tool("scale_tool", "<b>Scale Tool</b> (R)<br><br>Scales selected keys in time.", "Scale Tool", "scale");
    act_.scale_tool->setShortcut(QKeySequence("R"));
    act_.insert_tool = add_tool("insert_keys", "<b>Insert Keys Tool</b><br><br>Click a curve to insert a key at that frame.", "Insert Keys Tool", "insert");
    act_.select_tool->setChecked(true);
    tool_bar_->addSeparator();

    frame_field_ = new QLineEdit(tool_bar_);
    value_field_ = new QLineEdit(tool_bar_);
    frame_field_->setObjectName("dopeFrameField");
    value_field_->setObjectName("dopeValueField");
    frame_field_->setFixedSize(47, 20);
    value_field_->setFixedSize(53, 20);
    for (QLineEdit* le : {frame_field_, value_field_}) {
        if (le != frame_field_) le->setFixedSize(53, 20);
        QFont lf = le->font();
        lf.setPointSizeF(8.2);
        le->setFont(lf);
        le->setAlignment(Qt::AlignLeft | Qt::AlignVCenter);
    }
    frame_field_->setPlaceholderText("Frame");
    value_field_->setPlaceholderText("Value");
    frame_field_->setToolTip("Frame of the selected key");
    value_field_->setToolTip("Value of the selected key");
    tool_bar_->addWidget(frame_field_);
    tool_bar_->addWidget(value_field_);
    connect(frame_field_, &QLineEdit::returnPressed, this, [this] {
        if (!frame_field_->isModified()) return;
        bool ok = false;
        const double x = frame_field_->text().toDouble(&ok);
        if (!ok) return;
        QList<QPair<QString, int>> refs = selected_refs();
        if (refs.isEmpty()) return;
        QJsonArray keys;
        QSet<QPair<QString, double>> moved;
        for (const auto& r : refs) {
            keys.append(QJsonArray{r.first, r.second});
            moved.insert({r.first, x});
        }
        syncing_selection_ = true;
        canvas_->set_selected_keys(moved, false);
        syncing_selection_ = false;
        suppress_scene_refresh_ = true;
        if (clip_mode_) exec("clipKeys", QJsonObject{{"keys", keys}, {"time", x}});
        else exec("editKeys", QJsonObject{{"keys", keys}, {"time", x}});
        suppress_scene_refresh_ = false;
        frame_field_->clearFocus();
        refresh();
    });
    connect(value_field_, &QLineEdit::returnPressed, this, [this] {
        if (!value_field_->isModified()) return;
        bool ok = false;
        const double x = value_field_->text().toDouble(&ok);
        if (!ok) return;
        QList<QPair<QString, int>> refs = selected_refs();
        if (refs.isEmpty()) return;
        QJsonArray keys;
        for (const auto& r : refs) keys.append(QJsonArray{r.first, r.second});
        suppress_scene_refresh_ = true;
        if (clip_mode_) exec("clipKeys", QJsonObject{{"keys", keys}, {"value", x}});
        else exec("editKeys", QJsonObject{{"keys", keys}, {"value", x}});
        suppress_scene_refresh_ = false;
        value_field_->clearFocus();
        refresh();
    });
    tool_bar_->addSeparator();

    act_.frame_all = add_icon("frame_all", "Frame all displayed keys", "Frame all displayed keys", [this] { canvas_->frame_all(); });
    act_.frame_playback = add_icon("frame_playback", "Frame playback range", "Frame playback range", [this] { refresh_playback_range(); canvas_->frame_playback_range(); });
    act_.center_time = add_icon("center_time", "Center at current time", "Center at current time", [this] { canvas_->center_current_time(); });
    tool_bar_->addSeparator();
    act_.hierarchy_below = add_icon("hierarchy", "Hierarchy below/none", "Hierarchy below", [this] {
        hierarchy_below_ = act_.hierarchy_below->isChecked();
        refresh();
    }, true);
    act_.autoload_btn = add_icon("autoload", "Autoload from selection", "Autoload from selection", [this] {
        auto_load_ = act_.autoload_btn->isChecked();
        if (act_.auto_load) { QSignalBlocker b(act_.auto_load); act_.auto_load->setChecked(auto_load_); }
        if (!auto_load_) {
            loaded_nodes_.clear();
            for (const DopeObjectData& o : objects_) loaded_nodes_ << o.path;
        } else {
            refresh();
        }
        update_toolbar_state();
    }, true);
    act_.autoload_btn->setChecked(true);
    act_.load_btn = add_icon("load", "Load from selection", "Load from selection", [this] {
        loaded_nodes_.clear();
        for (const QJsonValue& v : ask("ls", QJsonObject{{"selection", true}, {"long", true}}).toArray()) loaded_nodes_ << v.toString();
        auto_load_ = false;
        refresh();
    });
    act_.load_btn->setEnabled(false);
    tool_bar_->addSeparator();
    act_.time_snap = add_icon("time_snap", "Time snap on/off", "Time snap", [this] {
        if (canvas_) canvas_->set_time_snap(act_.time_snap->isChecked());
    }, true);
    act_.time_snap->setChecked(false);
    auto* spacer = new QWidget(tool_bar_);
    spacer->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Preferred);
    tool_bar_->addWidget(spacer);
    add_icon("open_graph", "Open the Graph Editor", "Open the Graph Editor", [] { exec("GraphEditor"); });
    {
        QAction* a = tool_bar_->addAction(dope_icon("open_dope"), "");
        a->setText("Open the Dope Sheet");
        a->setToolTip("Open the Dope Sheet");
        a->setStatusTip("Open the Dope Sheet");
        connect(a, &QAction::triggered, this, [] { exec("DopeSheetEditor"); });
    }
    QAction* timeEditor = tool_bar_->addAction(dope_icon("open_time", true), "");
    timeEditor->setToolTip("Not implemented yet");
    timeEditor->setStatusTip("Not implemented yet");
    timeEditor->setEnabled(false);
    v->addWidget(tool_bar_);
}

void DopeSheet::bake_selected(bool options) {
    QJsonArray plugs = target_plugs();
    if (plugs.isEmpty()) return;
    refresh_playback_range();
    double lo = play_min_, hi = play_max_, sampleBy = 1.0;
    if (options) {
        QDialog d(this);
        d.setWindowTitle("Bake Channel Options");
        auto* lay = new QVBoxLayout(&d);
        auto* form = new QFormLayout;
        auto* start = new QDoubleSpinBox(&d);
        auto* end = new QDoubleSpinBox(&d);
        auto* sample = new QDoubleSpinBox(&d);
        for (QDoubleSpinBox* sb : {start, end}) { sb->setRange(-100000, 100000); sb->setDecimals(3); sb->setSingleStep(1.0); }
        sample->setRange(0.001, 100000); sample->setDecimals(3); sample->setSingleStep(1.0); sample->setValue(1.0);
        start->setValue(lo);
        end->setValue(hi);
        form->addRow("Start Time:", start);
        form->addRow("End Time:", end);
        form->addRow("Sample By:", sample);
        lay->addLayout(form);
        auto* buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &d);
        connect(buttons, &QDialogButtonBox::accepted, &d, &QDialog::accept);
        connect(buttons, &QDialogButtonBox::rejected, &d, &QDialog::reject);
        lay->addWidget(buttons);
        if (d.exec() != QDialog::Accepted) return;
        lo = start->value();
        hi = end->value();
        sampleBy = sample->value();
    }
    suppress_scene_refresh_ = true;
    begin_undo();
    exec("bakeResults", QJsonObject{{"args", plugs}, {"time", QString("%1:%2").arg(lo).arg(hi)}, {"sampleBy", sampleBy}});
    end_undo();
    suppress_scene_refresh_ = false;
    refresh();
}

void DopeSheet::offset_keys_dialog() {
    QDialog d(this);
    d.setWindowTitle("Offset Keys");
    auto* lay = new QVBoxLayout(&d);
    auto* form = new QFormLayout;
    auto* dt = new QDoubleSpinBox(&d);
    auto* dv = new QDoubleSpinBox(&d);
    for (QDoubleSpinBox* sb : {dt, dv}) { sb->setRange(-100000, 100000); sb->setDecimals(4); sb->setSingleStep(1.0); }
    form->addRow("Time Offset:", dt);
    form->addRow("Value Offset:", dv);
    lay->addLayout(form);
    auto* buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &d);
    connect(buttons, &QDialogButtonBox::accepted, &d, &QDialog::accept);
    connect(buttons, &QDialogButtonBox::rejected, &d, &QDialog::reject);
    lay->addWidget(buttons);
    if (d.exec() != QDialog::Accepted) return;
    QJsonArray refs;
    QList<QPair<QString, int>> sel = selected_refs();
    if (!sel.isEmpty()) {
        for (const auto& r : sel) refs.append(QJsonArray{r.first, r.second});
    } else {
        QSet<QString> curves = target_curves();
        for (const DopeObjectData& o : objects_)
            for (const DopeCurveData& c : o.curves)
                if (curves.contains(c.curve))
                    for (int i = 0; i < c.keys.size(); ++i) refs.append(QJsonArray{c.curve, i});
    }
    if (refs.isEmpty()) return;
    if (!sel.isEmpty() && std::abs(dt->value()) > 1e-12) {
        QSet<QPair<QString, double>> moved;
        for (const auto& s : canvas_->selected_keys()) moved.insert({s.first, s.second + dt->value()});
        canvas_->set_selected_keys(moved, false);
    }
    suppress_scene_refresh_ = true;
    if (clip_mode_) exec("clipKeys", QJsonObject{{"keys", refs}, {"timeOffset", dt->value()}, {"valueOffset", dv->value()}});
    else exec("editKeys", QJsonObject{{"keys", refs}, {"timeOffset", dt->value()}, {"valueOffset", dv->value()}});
    suppress_scene_refresh_ = false;
    refresh();
}

void DopeSheet::scale_keys_dialog() {
    if (!canvas_ || canvas_->selected_keys().isEmpty()) return;
    bool ok = false;
    double factor = QInputDialog::getDouble(this, "Scale Keys", "Time scale factor:", 1.0, 0.01, 1000.0, 3, &ok);
    if (!ok) return;
    QList<QPair<QString, double>> oldSel = canvas_->selected_times();
    if (oldSel.isEmpty()) return;
    double pivot = 1e300;
    for (const auto& k : oldSel) pivot = qMin(pivot, k.second);
    if (!sync_selection()) return;
    QSet<QPair<QString, double>> moved;
    for (const auto& k : oldSel) moved.insert({k.first, pivot + (k.second - pivot) * factor});
    if (clip_mode_) {
        QJsonArray refs;
        for (const auto& k : oldSel) {
            const auto& list = keys_.value(k.first);
            for (int i = 0; i < list.size(); ++i)
                if (std::abs(list[i].t - k.second) < 1e-6) { refs.append(QJsonArray{k.first, i}); break; }
        }
        canvas_->set_selected_keys(moved, false);
        suppress_scene_refresh_ = true;
        exec("clipKeys", QJsonObject{{"keys", refs}, {"timeScale", factor}, {"timePivot", pivot}});
        suppress_scene_refresh_ = false;
        refresh();
        return;
    }
    canvas_->set_selected_keys(moved, false);
    QJsonArray cs;
    for (const QString& c : target_curves()) cs.append(c);
    suppress_scene_refresh_ = true;
    exec("scaleKey", QJsonObject{{"args", cs}, {"selected", true}, {"timeScale", factor}, {"timePivot", pivot}});
    suppress_scene_refresh_ = false;
    refresh();
}

void DopeSheet::delete_keys_matching(const std::function<bool(const QString&, double)>& pred) {
    QSet<QString> curves = target_curves();
    if (curves.isEmpty()) return;
    QJsonArray refs;
    for (const QString& c : curves) {
        const auto& list = keys_.value(c);
        for (int i = 0; i < list.size(); ++i)
            if (pred(c, list[i].t)) refs.append(QJsonArray{c, i});
    }
    if (refs.isEmpty()) return;
    suppress_scene_refresh_ = true;
    if (clip_mode_) exec("clipKeys", QJsonObject{{"keys", refs}, {"delete", true}});
    else exec("editKeys", QJsonObject{{"keys", refs}, {"delete", true}});
    suppress_scene_refresh_ = false;
    refresh();
}

void DopeSheet::add_inbetween(int dir) {
    const QSet<QString> curves = target_curves();
    if (curves.isEmpty()) return;
    // Each target curve's plug, so keys can be placed on the curve itself.
    auto plug_for = [&](const QString& curve) -> QString {
        for (const DopeObjectData& o : objects_)
            for (const DopeCurveData& c : o.curves)
                if (c.curve == curve) return c.plug;
        return {};
    };
    if (dir > 0) {
        // Add a breakdown key halfway between each selected key and the next key on its curve.
        QList<QPair<QString, double>> added;
        QList<QPair<QString, double>> clipAdded;
        const auto selected = canvas_ ? canvas_->selected_times() : QList<QPair<QString, double>>();
        for (const QString& curve : curves) {
            const auto& list = keys_.value(curve);
            if (list.size() < 2) continue;
            double lo = 1e300, hi = -1e300;
            bool haveSel = false;
            for (const auto& s : selected) {
                if (s.first != curve) continue;
                lo = qMin(lo, s.second);
                hi = qMax(hi, s.second);
                haveSel = true;
            }
            QList<double> mids;
            if (haveSel) {
                for (const DopeKey& k : list) {
                    if (k.t < lo - 1e-6 || k.t > hi + 1e-6) continue;
                    const DopeKey* next = nullptr;
                    for (const DopeKey& n : list)
                        if (n.t > k.t + 1e-6 && (!next || n.t < next->t)) next = &n;
                    if (!next || next->t - k.t <= 1.0 + 1e-6) continue;
                    const double mid = std::round((k.t + next->t) * 0.5);
                    if (mid <= k.t + 1e-6 || mid >= next->t - 1e-6) continue;
                    bool exists = false;
                    for (const DopeKey& e : list) if (std::abs(e.t - mid) < 1e-6) { exists = true; break; }
                    if (!exists && !mids.contains(mid)) mids << mid;
                }
            }
            if (clip_mode_) {
                for (double mid : mids) clipAdded.append({curve, mid});
                continue;
            }
            const QString plug = plug_for(curve);
            if (plug.isEmpty()) continue;
            for (double mid : mids) added.append({plug, mid});
        }
        if (added.isEmpty() && clipAdded.isEmpty()) return;
        suppress_scene_refresh_ = true;
        begin_undo();
        if (clip_mode_) {
            for (const auto& a : clipAdded)
                exec("clipKeys", QJsonObject{{"curves", QJsonArray{a.first}}, {"insert", true}, {"time", a.second}, {"breakdown", true}});
        } else {
            for (const auto& a : added)
                exec("setKeyframe", QJsonObject{{"args", QJsonArray{a.first}}, {"time", a.second}, {"breakdown", true}, {"insert", true}});
        }
        end_undo();
        suppress_scene_refresh_ = false;
        refresh();
        return;
    }
    // Remove the selected breakdown keys; with none selected, every breakdown on the target curves.
    QJsonArray refs;
    bool selectedBreakdown = false;
    if (canvas_) {
        for (const auto& s : canvas_->selected_keys()) {
            for (const DopeKey& k : keys_.value(s.first))
                if (std::abs(k.t - s.second) < 1e-6 && k.breakdown) {
                    selectedBreakdown = true;
                    int idx = -1;
                    const auto& list = keys_.value(s.first);
                    for (int i = 0; i < list.size(); ++i) if (std::abs(list[i].t - k.t) < 1e-6) { idx = i; break; }
                    if (idx >= 0) refs.append(QJsonArray{s.first, idx});
                }
        }
    }
    if (!selectedBreakdown) {
        for (const QString& curve : curves) {
            const auto& list = keys_.value(curve);
            for (int i = 0; i < list.size(); ++i)
                if (list[i].breakdown) refs.append(QJsonArray{curve, i});
        }
    }
    if (refs.isEmpty()) return;
    suppress_scene_refresh_ = true;
    if (clip_mode_) exec("clipKeys", QJsonObject{{"keys", refs}, {"delete", true}});
    else exec("editKeys", QJsonObject{{"keys", refs}, {"delete", true}});
    suppress_scene_refresh_ = false;
    refresh();
}

void DopeSheet::lock_selected(bool lock) {
    QJsonArray plugs = target_plugs();
    if (plugs.isEmpty()) return;
    suppress_scene_refresh_ = true;
    begin_undo();
    for (const QJsonValue& p : plugs)
        exec("setAttr", QJsonObject{{"args", QJsonArray{p.toString()}}, {"lock", lock}});
    end_undo();
    suppress_scene_refresh_ = false;
    refresh();
}

void DopeSheet::mute_selected(bool mute) {
    QJsonArray plugs = target_plugs();
    if (plugs.isEmpty()) return;
    suppress_scene_refresh_ = true;
    begin_undo();
    for (const QJsonValue& p : plugs) {
        QJsonObject call{{"args", QJsonArray{p.toString()}}};
        if (!mute) call["disable"] = true;
        exec("muteChannel", call);
    }
    end_undo();
    suppress_scene_refresh_ = false;
    refresh();
}

void DopeSheet::show_search() {
    bool ok = false;
    QString text = QInputDialog::getText(this, "Search", "Search Dope Sheet:", QLineEdit::Normal, search_text_, &ok);
    if (!ok) return;
    search_text_ = text.trimmed();
    rebuild_rows();
}

void DopeSheet::open_anim_spreadsheet() {
    mel("if (`exists OpenAnimSpreadsheet`) OpenAnimSpreadsheet \"\"; else SpreadSheetEditor;");
    Host::get()->poke();
}

void DopeSheet::show_canvas_context(const QPoint& globalPos) {
    DopeMenu menu(this);
    auto add_edit_actions = [&](QMenu* m) {
        plain_action(m, "Undo", [this] { aztek_undo(); Host::get()->poke(); refresh(); })->setShortcut(QKeySequence("Ctrl+Z"));
        plain_action(m, "Redo", [this] { aztek_redo(); Host::get()->poke(); refresh(); })->setShortcut(QKeySequence("Ctrl+Y"));
        m->addSeparator();
        opt_action(m, "Cut", [this] { edit_cut(false); }, {}, [this] { edit_cut(true); });
        opt_action(m, "Copy", [this] { edit_copy(false); }, {}, [this] { edit_copy(true); });
        opt_action(m, "Paste", [this] { edit_paste(false); }, {}, [this] { edit_paste(true); });
        opt_action(m, "Delete", [this] { edit_delete(false); }, {}, [this] { edit_delete(true); });
        opt_action(m, "Snap", [this] { edit_snap(false); }, {}, [this] { edit_snap(true); });
        plain_action(m, "Select Unsnapped", [this] { if (canvas_) canvas_->select_unsnapped(); });
    };
    add_edit_actions(&menu);
    menu.addSeparator();
    QMenu* editSub = sub_menu(&menu, "Edit");
    opt_action(editSub, "Scale", [this] { scale_keys_dialog(); });
    QMenu* transSub = sub_menu(editSub, "Transformation Tools");
    build_transformation_tools(transSub);
    QMenu* viewSub = sub_menu(&menu, "View");
    build_view_menu(viewSub);
    menu.addSeparator();
    QMenu* channelsSub = sub_menu(&menu, "Channels");
    build_channels_menu(channelsSub);
    QMenu* keysSub = sub_menu(&menu, "Keys");
    build_keys_menu(keysSub);
    menu.exec(globalPos);
}

void DopeSheet::on_row_context(int row, const QPoint& globalPos) {
    DopeRow clicked;
    if (row >= 0 && row < rows_.size()) clicked = rows_[row];
    if (clicked.data && !is_section_header_kind(clicked.kind) && !selected_rows_.contains(clicked.key))
        on_row_clicked(row, Qt::NoModifier, DopePart::Body);
    QSet<QString> target = row_selected_curves();
    if (target.isEmpty() && clicked.data) for (const QString& c : clicked.curves) target.insert(c);
    if (target.isEmpty()) target = selected_key_curves();

    DopeMenu menu(this);
    check_action(&menu, "Show DAG Objects Only", show_dag_only_, [this](bool on) {
        show_dag_only_ = on;
        rebuild_rows();
    });
    check_action(&menu, "Shapes", show_shapes_, [this](bool on) {
        show_shapes_ = on;
        rebuild_rows();
    });
    menu.addSeparator();
    plain_action(&menu, "Collapse All Attributes", [this] {
        for (const DopeObjectData& o : objects_) collapsed_attrs_.insert(object_key(o));
        rebuild_rows();
    });
    plain_action(&menu, "Expand All Attributes", [this] {
        collapsed_attrs_.clear();
        rebuild_rows();
    });
    menu.addSeparator();
    plain_action(&menu, "Reveal Selected", [this] {
        if (!outliner_) return;
        // Clear the hidden/collapsed state, then scroll the first selected row into view.
        collapsed_attrs_.clear();
        hidden_objects_.clear();
        hidden_curves_.clear();
        rebuild_rows();
        int first = -1;
        for (int i = 0; i < rows_.size(); ++i)
            if (selected_rows_.contains(rows_[i].key)) { first = i; break; }
        if (first >= 0) {
            const int y = qMax(0, first * 25 - 50);
            outliner_->set_scroll(y);
            canvas_->set_scroll(y);
        }
    });
    {
        QMenu* hideMenu = sub_menu(&menu, "Hide In Outliner");
        const bool canHide = clicked.kind == DopeRow::Kind::ObjectRow || clicked.kind == DopeRow::Kind::ChannelSetObject ||
                             !clicked.curves.isEmpty();
        plain_action(hideMenu, "Hide", [this, clicked] {
            if (clicked.kind == DopeRow::Kind::ObjectRow || clicked.kind == DopeRow::Kind::ChannelSetObject) {
                hidden_objects_.insert(clicked.path);
            } else {
                for (const QString& c : clicked.curves) hidden_curves_.insert(c);
            }
            rebuild_rows();
        })->setEnabled(canHide);
        plain_action(hideMenu, "Unhide", [this] {
            hidden_objects_.clear();
            hidden_curves_.clear();
            rebuild_rows();
        });
    }
    {
        QMenu* refMenu = sub_menu(&menu, "Reference");
        unavailable_action(refMenu, "Export Selection As Reference...");
    }
    {
        QMenu* assemblyMenu = sub_menu(&menu, "Scene Assembly");
        QAction* a = assemblyMenu->addAction("No scene assembly node is selected.");
        a->setEnabled(false);
    }
    menu.addSeparator();
    const bool onSetRow = clicked.kind == DopeRow::Kind::ChannelSetRow ||
                          [&] { for (const DopeRow& r : rows_) if (selected_rows_.contains(r.key) && r.kind == DopeRow::Kind::ChannelSetRow) return true; return false; }();
    QMenu* setsMenu = sub_menu(&menu, "Channel Sets");
    plain_action(setsMenu, "Create Channel Set", [this, target] {
        create_channel_set(target);
    });
    QAction* delSet = plain_action(setsMenu, "Delete Channel Set", [this, clicked] {
        QString id;
        if (clicked.kind == DopeRow::Kind::ChannelSetRow) id = clicked.path;
        if (id.isEmpty())
            for (const DopeRow& r : rows_)
                if (selected_rows_.contains(r.key) && r.kind == DopeRow::Kind::ChannelSetRow) { id = r.path; break; }
        delete_channel_set(id);
    });
    delSet->setEnabled(onSetRow);
    setsMenu->addSeparator();
    QMenu* addTo = sub_menu(setsMenu, "Add Selection to Set");
    QMenu* removeFrom = sub_menu(setsMenu, "Remove Selection from Set");
    for (const DopeChannelSetData& s : sets_) {
        plain_action(addTo, s.name, [this, id = s.id, target] { add_to_channel_set(id, target, true); refresh(); });
        plain_action(removeFrom, s.name, [this, id = s.id, target] { add_to_channel_set(id, target, false); refresh(); });
    }
    if (sets_.isEmpty()) {
        unavailable_action(addTo, "No Channel Sets");
        unavailable_action(removeFrom, "No Channel Sets");
    }
    setsMenu->addSeparator();
    QAction* selMembers = plain_action(setsMenu, "Select Set Members", [this, clicked] {
        QString id = clicked.kind == DopeRow::Kind::ChannelSetRow ? clicked.path : QString();
        if (id.isEmpty()) for (const DopeRow& r : rows_) if (selected_rows_.contains(r.key) && r.kind == DopeRow::Kind::ChannelSetRow) id = r.path;
        QSet<QPair<QString, double>> keys;
        QJsonArray nodes;
        QSet<QString> nodeSeen;
        for (const DopeChannelSetData& s : sets_) {
            if (s.id != id) continue;
            for (const QString& c : s.curves)
                for (const DopeKey& k : keys_.value(c)) keys.insert({c, k.t});
        }
        for (const DopeObjectData& o : objects_) {
            bool used = false;
            for (const DopeCurveData& c : o.curves)
                if (!nodeSeen.contains(o.path) && [&] { for (const auto& k : keys) if (k.first == c.curve) return true; return false; }()) used = true;
            if (used) { nodeSeen.insert(o.path); nodes.append(o.path); }
        }
        if (!nodes.isEmpty()) exec_quiet("select", QJsonObject{{"replace", true}, {"args", nodes}});
        syncing_selection_ = true;
        canvas_->set_selected_keys(keys, false);
        syncing_selection_ = false;
        update_fields();
        set_scene_key_selection();
        update_visibility();
    });
    selMembers->setEnabled(onSetRow);
    setsMenu->addSeparator();
    plain_action(setsMenu, "Reset Channel Set Colors", [this] { reset_channel_set_colors(); });
    setsMenu->addSeparator();
    plain_action(setsMenu, "Import...", [this] { import_channel_sets(); });
    plain_action(setsMenu, "Export All...", [this] { export_channel_sets(true); });
    QAction* expSel = plain_action(setsMenu, "Export Selection...", [this] { export_channel_sets(false); });
    expSel->setEnabled(onSetRow);
    menu.addSeparator();
    {
        QMenu* assetMenu = sub_menu(&menu, "Asset");
        unavailable_action(assetMenu, "Select Asset Contents");
    }
    menu.addSeparator();
    {
        QMenu* displayMenu = sub_menu(&menu, "Display");
        auto add_check = [&](QMenu* m, const QString& label, const QString& key, bool checked) {
            QAction* a = m->addAction(label);
            a->setCheckable(true);
            a->setChecked(checked);
            connect(a, &QAction::toggled, this, [this, key](bool on) {
                if (on) display_checks_.insert(key);
                else display_checks_.remove(key);
                if (key == "showMuteInformation" && outliner_) outliner_->set_show_mute_info(on);
                if (key == "attributes" || key == "setMembers" || key == "showNamespace") rebuild_rows();
            });
            return a;
        };
        auto add_disabled_check = [&](QMenu* m, const QString& label, const QString& key, bool checked) {
            QAction* a = m->addAction(label);
            a->setCheckable(true);
            a->setChecked(checked);
            a->setEnabled(false);
            a->setToolTip("Not implemented yet");
            return a;
        };
        add_disabled_check(displayMenu, "Assigned Materials", "assignedMaterials", display_checks_.contains("assignedMaterials"));
        add_disabled_check(displayMenu, "Time Editor", "timeEditor", display_checks_.contains("timeEditor"));
        add_disabled_check(displayMenu, "Reference Nodes", "referenceNodes", display_checks_.contains("referenceNodes"));
        add_disabled_check(displayMenu, "Reference Members", "referenceMembers", display_checks_.contains("referenceMembers"));
        add_check(displayMenu, "Attributes (Channels)", "attributes", display_checks_.contains("attributes"));
        add_check(displayMenu, "Set Members", "setMembers", display_checks_.contains("setMembers"));
        add_disabled_check(displayMenu, "Connected", "connected", display_checks_.contains("connected"));
        add_check(displayMenu, "Show Namespace", "showNamespace", display_checks_.contains("showNamespace"));
        add_disabled_check(displayMenu, "Ignore 'Hidden In Outliner'", "ignoreHidden", display_checks_.contains("ignoreHidden"));
        add_disabled_check(displayMenu, "Ignore 'Use Outliner Color'", "ignoreOutlinerColor", display_checks_.contains("ignoreOutlinerColor"));
        add_check(displayMenu, "Show Mute Information", "showMuteInformation", display_checks_.contains("showMuteInformation"));
        displayMenu->addSeparator();
        add_disabled_check(displayMenu, "Organize by Layer", "organizeByLayer", display_checks_.contains("organizeByLayer"));
        add_disabled_check(displayMenu, "Organize by Clip", "organizeByClip", display_checks_.contains("organizeByClip"));
        add_disabled_check(displayMenu, "Auto-expand Layers", "autoExpandLayers", display_checks_.contains("autoExpandLayers"));
        displayMenu->addSeparator();
        auto add_radio_menu = [&](const QString& title, const QString& prefix, const QStringList& items, int defaultIndex, bool enabled) {
            QMenu* m = sub_menu(displayMenu, title);
            QActionGroup* group = new QActionGroup(m);
            group->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
            const int current = display_radio_.value(prefix, defaultIndex);
            for (int i = 0; i < items.size(); ++i) {
                QAction* a = m->addAction(items.at(i));
                a->setCheckable(true);
                a->setChecked(i == current);
                group->addAction(a);
                if (!enabled) {
                    a->setEnabled(false);
                    a->setToolTip("Not implemented yet");
                } else {
                    connect(a, &QAction::toggled, this, [this, prefix, i](bool on) {
                        if (!on) return;
                        display_radio_.insert(prefix, i);
                        rebuild_rows();
                    });
                }
            }
            if (!enabled) m->menuAction()->setEnabled(false);
            return m;
        };
        add_radio_menu("Advanced Asset Contents", "advancedAsset", {"Under Asset", "Under Parent", "Both", "None"}, 1, false);
        add_radio_menu("Channel Names", "channelNames", {"Nice", "Long", "Short"}, 0, true);
        add_radio_menu("Sort Order", "sortOrder", {"Scene Hierarchy", "Alphabetical Within Type"}, 0, true);
        add_radio_menu("Attribute Order", "attributeOrder", {"Default", "Alphabetical, ascend", "Alphabetical, descend"}, 0, true);
        QMenu* animMenu = sub_menu(displayMenu, "Animation Layers Filter");
        animMenu->menuAction()->setEnabled(false);
        QActionGroup* ag = new QActionGroup(animMenu);
        ag->setExclusionPolicy(QActionGroup::ExclusionPolicy::Exclusive);
        const QStringList animItems{"From Layer Editor Show Options", "All Affecting", "Active", "Selected", "Active and Selected"};
        const int animCurrent = display_radio_.value("animationLayers", 1);
        for (int i = 0; i < animItems.size(); ++i) {
            QAction* a = animMenu->addAction(animItems.at(i));
            a->setCheckable(true);
            a->setChecked(i == animCurrent);
            a->setEnabled(false);
            a->setToolTip("Not implemented yet");
            ag->addAction(a);
        }
        animMenu->addSeparator();
        add_disabled_check(animMenu, "Show Layer Weight", "showLayerWeight", display_checks_.contains("showLayerWeight"));
    }
    {
        QMenu* showMenu = sub_menu(&menu, "Show");
        build_show_contents(showMenu);
    }
    menu.addSeparator();
    {
        QMenu* renderMenu = sub_menu(&menu, "Render Setup");
        unavailable_action(renderMenu, "Find In All Render Layers");
        unavailable_action(renderMenu, "Find In Selected Render Layers");
        QMenu* findMenu = sub_menu(renderMenu, "Find In Render Layer");
        unavailable_action(findMenu, "Not implemented yet");
    }
    menu.exec(globalPos);
}

} // namespace az
