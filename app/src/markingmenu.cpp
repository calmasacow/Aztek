#include "markingmenu.h"
#include "viewport.h"
#include "widgets.h"
#include "themes.h"

#include <QApplication>
#include <QCoreApplication>
#include <QDateTime>
#include <QImage>
#include <QKeyEvent>
#include <QLineF>
#include <QMouseEvent>
#include <QPainter>
#include <QScopedValueRollback>
#include <QTimer>
#include <cmath>

namespace az {

namespace {
const int kH = 19;
const int kRadius = 92;
const int kListH = 19;
const int kListLeft = 24;
const int kListRight = 24;
// Reference compass rows relative to the cursor: N, NE, E, SE, S, SW, W, NW; side offsets are the near edge.
const int kRowY[8] = {-55, -29, 0, 29, 55, 29, 0, -29};
const int kSideX[8] = {0, 40, 56, 40, 0, -40, -56, -40};
bool painting_view = false;
// The menus a submenu was opened from, outermost first: where each was centred and what it held.
QList<QPair<QPoint, QList<MarkItem>>>& parents() {
    static QList<QPair<QPoint, QList<MarkItem>>> list;
    return list;
}
} // namespace

void update_menu_overlays(QWidget* window) {
    if (painting_view) return;
    for (auto* view : window->findChildren<ViewportWidget*>()) {
        if (view->window() == window && view->isVisible()) view->menu_overlay_changed();
    }
}

QImage paint_menu_overlays(QWidget* view, QPoint& offset) {
    auto* window = view->window();
    QList<QWidget*> menus;
    QRect bounds;
    for (auto* widget : window->findChildren<QWidget*>(Qt::FindDirectChildrenOnly)) {
        if (widget->isWindow() || !widget->isVisible()) continue;
        if (auto* hotbox = qobject_cast<Hotbox*>(widget))
            bounds = bounds.united(hotbox->painted_bounds().translated(hotbox->pos()));
        else if (qobject_cast<MarkingMenu*>(widget))
            bounds = bounds.united(widget->geometry());
        else
            continue;
        menus.append(widget);
    }
    const QPoint view_origin = view->mapTo(window, QPoint());
    bounds = bounds.intersected(QRect(view_origin, view->size()));
    if (bounds.isEmpty()) return {};
    const double scale = view->devicePixelRatioF();
    offset = (bounds.topLeft() - view_origin) * scale;
    QImage image(bounds.size() * scale, QImage::Format_RGBA8888);
    image.setDevicePixelRatio(scale);
    image.fill(Qt::transparent);
    QScopedValueRollback<bool> drawing(painting_view, true);
    QPainter painter(&image);
    for (auto* menu : menus)
        menu->render(&painter, menu->pos() - bounds.topLeft(), QRegion(), QWidget::DrawChildren);
    return image;
}

void MarkingMenu::show_at(QPoint global, const QList<MarkItem>& items, QWidget* owner, bool hotbox_zone, bool center_list, QWidget* return_focus) {
    parents().clear();
    if (!owner) {
        if (auto* at = QApplication::widgetAt(global)) owner = at->window();
        else owner = QApplication::activeWindow();
    }
    if (owner && !items.isEmpty()) open(global, items, owner, hotbox_zone, center_list, false, return_focus);
}

void MarkingMenu::show_held(QPoint global, const QList<MarkItem>& items, QWidget* owner) {
    parents().clear();
    open(global, items, owner, false, false, true);
}

void MarkingMenu::open(QPoint global, const QList<MarkItem>& items, QWidget* owner, bool hotbox_zone, bool center_list, bool held, QWidget* return_focus) {
    auto* m = new MarkingMenu(global, items, owner, hotbox_zone, center_list);
    m->held_ = held;
    m->return_focus_ = return_focus;
    m->setAttribute(Qt::WA_DeleteOnClose);
    m->show();
    m->raise();
    m->grabMouse();
    m->setFocus();
    qApp->installEventFilter(m);
}

MarkingMenu::MarkingMenu(QPoint global, const QList<MarkItem>& items, QWidget* owner, bool hotbox_zone, bool center_list)
    : QWidget(owner), items_(items),
      opening_point_(global), hotbox_zone_(hotbox_zone), center_list_(center_list) {
    QStringList labels;
    for (const MarkItem& it : items_) labels << it.label;
    setProperty("azMenuLabels", labels);
    setCursor(Qt::ArrowCursor);
    setMouseTracking(true);
    setFocusPolicy(Qt::StrongFocus);
    {
        QFont text = font();
        text.setPixelSize(11);
        if (hotbox_zone_) text.setBold(true);
        setFont(text);
    }
    QFontMetrics fm(font());
    // Lay out round a centre, then size the window to fit.
    QList<QRect> rs;
    // A menu with nothing round the compass (a submenu's list) starts just under the cursor.
    compass_ = false;
    for (const MarkItem& it : items_) compass_ |= it.dir >= 0;
    int list_w = 40;
    for (const MarkItem& it : items_) {
        if (it.dir < 0) {
            const int w = kListLeft + fm.horizontalAdvance(it.label) + kListRight
                + ((it.option || it.optionBox) ? 12 : 0) + (!it.sub.isEmpty() ? 12 : 0);
            list_w = qMax(list_w, w);
        }
    }
    const int list_x = compass_ ? -list_w / 2 : -list_w / 2;
    int list_y = compass_ ? 88 : 14;
    QList<QRect> rules;
    for (const MarkItem& it : items_) {
        QRect r;
        if (it.dir >= 0) {
            // Widths use the reference's 25/24 side padding; the compass rows and near edges are fixed by direction.
            int icon_extra = it.option ? 4 : 0;
            int w = qMax(24, fm.horizontalAdvance(it.label) + (hotbox_zone_ ? 50 : 49) + icon_extra);
            if (it.checkable) w = qMax(w, fm.horizontalAdvance(it.label) + 49 + 11);
            if (it.width > 0) w = it.width;
            const int h = hotbox_zone_ ? 21 : kH;
            const int cx = kSideX[it.dir], cy = kRowY[it.dir];
            int left;
            if (it.dir == 0 || it.dir == 4) left = -w / 2;
            else if (it.dir < 4) left = cx;
            else left = cx - w + 1;
            r = QRect(left, cy - h / 2, w, h);
        } else {
            if (it.section) {
                r = QRect(list_x, list_y, list_w, 14);
                list_y += 16;
            } else {
                if (it.separator && !rs.isEmpty()) {
                    list_y += 5;
                    rules.append(QRect(list_x, list_y - 4, list_w, 1));
                }
                r = QRect(list_x, list_y, list_w, kListH);
                list_y += 20;
            }
        }
        rs.append(r);
    }
    list_bg_ = QRect();
    bool first_list = true;
    for (int i = 0; i < items_.size(); ++i) {
        if (items_[i].dir >= 0) continue;
        if (first_list) {
            list_bg_ = rs[i];
            first_list = false;
        } else {
            list_bg_ = list_bg_.united(rs[i]);
        }
    }
    QRect bound(-6, -6, 12, 12);
    for (const QRect& r : rs) bound = bound.united(r);
    if (!list_bg_.isNull()) bound = bound.united(list_bg_);
    const QRect area = QRect(owner->mapToGlobal(QPoint()), owner->size()).adjusted(4, 4, -4, -4);
    if (area.width() >= bound.width())
        global.setX(qBound(area.left() - bound.left(), global.x(), area.right() - bound.right()));
    if (area.height() >= bound.height())
        global.setY(qBound(area.top() - bound.top(), global.y(), area.bottom() - bound.bottom()));
    if (!parents().isEmpty()) {
        has_back_ = true;
        back_ = parents().last().first - global;
        bound = bound.united(QRect(back_ - QPoint(7, 7), QSize(14, 14)));
    }
    bound.adjust(-4, -4, 4, 4);
    center_ = -bound.topLeft();
    for (QRect& r : rs) r.translate(center_);
    for (QRect& r : rules) r.translate(center_);
    if (!list_bg_.isNull()) list_bg_.translate(center_);
    rects_ = rs;
    rules_ = rules;
    resize(bound.size());
    move(owner->mapFromGlobal(global - center_));
    cursor_ = opening_point_ - (global - center_);
    if (has_back_) back_ += center_;
    sub_timer_ = new QTimer(this);
    sub_timer_->setSingleShot(true);
    sub_timer_->setInterval(kSubmenuDelayMs);
    connect(sub_timer_, &QTimer::timeout, this, [this] {
        if (sub_pending_ >= 0 && sub_pending_ == hover_) open_sub(sub_pending_);
    });
    opened_ms_ = QDateTime::currentMSecsSinceEpoch();
}

int MarkingMenu::item_at(QPoint p, bool stroke) const {
    for (int i = 0; i < rects_.size(); ++i)
        if (rects_[i].contains(p)) return items_[i].enabled ? i : -1;

    const QPoint d = p - center_;
    if (!stroke || d.manhattanLength() <= 8) return -1;

    // Mouse events can jump over a whole row. Use the last item crossed on the way to this sample.
    if (p != cursor_) {
        const QLineF segment(p, cursor_);
        qreal nearest = segment.length();
        int crossed = -1;
        for (int i = 0; i < rects_.size(); ++i) {
            const QRect& r = rects_[i];
            if (!items_[i].enabled || r.contains(cursor_)) continue;
            const QPolygonF border{QRectF(r)};
            for (int edge = 1; edge < border.size(); ++edge) {
                QPointF hit;
                if (segment.intersects(QLineF(border[edge - 1], border[edge]), &hit) != QLineF::BoundedIntersection) continue;
                const qreal distance = QLineF(p, hit).length();
                if (distance >= nearest) continue;
                nearest = distance;
                crossed = i;
            }
        }
        if (crossed >= 0) return crossed;
    }

    // A compass mark can also pick an item by direction before reaching its box.
    if (std::hypot(d.x(), d.y()) > 28) {
        double a = std::atan2(double(d.x()), double(-d.y()));
        int dir = int(std::lround(a / (M_PI / 4.0)) + 8) % 8;
        for (int i = 0; i < items_.size(); ++i)
            if (items_[i].dir == dir && items_[i].enabled && p.y() < rects_.value(i).bottom() + kRadius) return i;
    }
    return hover_;
}

std::function<void(const QString&, const std::function<void()>&)>& MarkingMenu::around() {
    static std::function<void(const QString&, const std::function<void()>&)> hook;
    return hook;
}

void MarkingMenu::open_sub(int i) {
    const QList<MarkItem> sub = items_[i].sub;
    QPoint at = mapToGlobal(rects_[i].center());
    if (hotbox_zone_ && items_[i].dir == 2) at.setX(mapToGlobal(rects_[i].topRight()).x() + 40);
    parents().append({mapToGlobal(center_), items_});
    releaseMouse();
    close();
    open(at, sub, parentWidget(), hotbox_zone_, center_list_, held_, return_focus_);
}

// Back over the dot: the menu this one came from opens again where it was.
void MarkingMenu::back_to_parent() {
    if (parents().isEmpty()) return;
    const auto up = parents().takeLast();
    releaseMouse();
    close();
    open(up.first, up.second, parentWidget(), hotbox_zone_, center_list_, held_, return_focus_);
}

QRect MarkingMenu::option_box(int i) const {
    const QRect r = rects_[i];
    return QRect(r.right() - 15, r.top() + 4, 11, 11);
}

void MarkingMenu::pick(int i, bool option) {
    if (i >= 0 && !items_[i].sub.isEmpty()) {
        open_sub(i);
        return;
    }
    releaseMouse();
    close();
    parents().clear();
    if (return_focus_) return_focus_->setFocus();
    if (i < 0) return;
    if (option && (items_[i].option || items_[i].optionBox)) {
        if (items_[i].optionEnabled && items_[i].option) items_[i].option();
        return;
    }
    if (items_[i].fn) {
        auto fn = items_[i].fn;
        if (!held_ && around()) around()(items_[i].label, fn);
        else fn();
    }
}

void MarkingMenu::paintEvent(QPaintEvent*) {
    update_menu_overlays(window());
    QPainter p(this);
    p.setRenderHint(QPainter::Antialiasing, true);
    const bool classic = classic_theme();
    const QColor hi = classic ? QColor(82, 133, 166) : theme_color("hi");
    const QColor listBg = classic ? QColor(82, 82, 82) : theme_color("menu");
    const QColor ruleInk = classic ? QColor(111, 111, 111) : theme_color("border");
    const QColor disabledInk = classic ? QColor(125, 125, 125) : theme_color("disabled");
    const QColor textInk = classic ? QColor(238, 238, 238) : palette().color(QPalette::WindowText);
    const QColor hotInk = classic ? QColor(255, 255, 255) : palette().color(QPalette::HighlightedText);
    if (hotbox_zone_) {
        p.setPen(QPen(classic ? QColor(215, 215, 215) : theme_color("dim"), 1));
        if (has_back_) p.drawLine(back_, center_);
        if (hover_ >= 0 && dragged_) p.drawLine(center_, cursor_);
    }
    // The cursor dot: 11 pixels across, flat grey, as the reference draws it.
    p.setRenderHint(QPainter::Antialiasing, false);
    p.setPen(Qt::NoPen);
    p.setBrush(classic ? (hotbox_zone_ ? QColor(112, 112, 112) : QColor(128, 128, 128))
                       : (hotbox_zone_ ? theme_color("dim") : theme_color("text")));
    p.drawEllipse(center_ - QPoint(5, 5), 10, 10);
    if (!hotbox_zone_ && hover_ >= 0 && items_[hover_].dir >= 0) {
        p.setRenderHint(QPainter::Antialiasing, true);
        p.setPen(QPen(classic ? QColor(230, 230, 230) : hi, 1.5));
        p.drawLine(center_, rects_[hover_].center());
        p.setRenderHint(QPainter::Antialiasing, false);
    }
    if (has_back_) {
        p.setPen(QPen(classic ? QColor(30, 30, 30) : theme_color("border"), 1.0));
        p.setBrush(classic ? (hotbox_zone_ ? QColor(112, 112, 112) : QColor(160, 160, 160)) : theme_color("button"));
        p.drawEllipse(back_, 4, 4);
    }
    // List background is one continuous panel in the reference; rows are packed with 1 px between and a 5 px rule gap.
    if (!list_bg_.isNull()) {
        p.fillRect(list_bg_, listBg);
        for (const QRect& r : rules_) {
            p.fillRect(QRect(list_bg_.left(), r.top(), list_bg_.width(), 1), ruleInk);
        }
    }
    for (int i = 0; i < items_.size(); ++i) {
        const MarkItem& it = items_[i];
        QRect r = rects_[i];
        bool hot = i == hover_ && !it.section;
        if (it.section) {
            p.setPen(classic ? QColor(150, 150, 150) : theme_color("dim"));
            QFont sf = font();
            sf.setItalic(true);
            sf.setPixelSize(10);
            p.setFont(sf);
            const QFontMetrics sfm(sf);
            const QString label = it.label;
            p.drawText(QRect(r.left() + 6, r.top(), r.width() - 12, r.height()), Qt::AlignVCenter | Qt::AlignLeft, label);
            const int lx = r.left() + 6 + sfm.horizontalAdvance(label) + 8;
            if (lx < r.right() - 6) {
                p.setPen(ruleInk);
                p.drawLine(QPoint(lx, r.center().y()), QPoint(r.right() - 6, r.center().y()));
            }
            p.setFont(font());
            continue;
        }
        if (it.dir >= 0) {
            p.setPen(Qt::NoPen);
            p.setBrush(hot ? hi : (classic ? QColor(82, 82, 82) : listBg));
            if (hotbox_zone_) p.setBrush(hot ? hi : (classic ? QColor(78, 78, 78) : listBg));
            p.drawRect(r);
            if (hotbox_zone_) {
                p.setPen(QPen(classic ? QColor(25, 25, 25) : theme_color("border"), 1.0));
                p.setBrush(Qt::NoBrush);
                p.drawRect(r.adjusted(0, 0, -1, -1));
            }
        } else if (hot) {
            p.setPen(Qt::NoPen);
            p.setBrush(hi);
            p.drawRect(QRect(r.left(), r.top(), r.width(), kListH));
        }
        const QColor ink = it.enabled ? (hot ? hotInk : textInk) : disabledInk;
        p.setPen(ink);
        QString text = it.label;
        int left = r.left() + 24;
        if (it.checkable) {
            const QRect box(r.left() + 4, r.top() + 4, 11, 11);
            p.setPen(QPen(classic ? QColor(187, 187, 187) : theme_color("handle"), 1.0));
            p.setBrush(classic ? QColor(48, 48, 48) : theme_color("base"));
            p.drawRect(box);
            if (it.checked) {
                p.setPen(QPen(ink, 1.6));
                p.drawPolyline(QPolygon({box.topLeft() + QPoint(2, 5), box.topLeft() + QPoint(5, 8), box.topLeft() + QPoint(9, 2)}));
            }
            p.setPen(ink);
            left = r.left() + 24;
        } else if (!it.icon.isNull()) {
            const QIcon::Mode mode = it.enabled ? QIcon::Normal : QIcon::Disabled;
            it.icon.paint(&p, QRect(r.left() + 4, r.top() + 1, 16, 16), Qt::AlignCenter, mode);
            left = r.left() + 24;
        } else if (it.checked) {
            text = QString::fromUtf8("✓ ") + text;
        }
        const bool hasOption = it.option || it.optionBox;
        int rightPad = hasOption ? 20 : 6;
        if (!it.sub.isEmpty()) rightPad = qMax(rightPad, 16);
        if (hotbox_zone_) p.drawText(r, Qt::AlignCenter, text);
        else {
            p.setRenderHint(QPainter::Antialiasing, true);
            p.drawText(QRect(left, r.top(), r.right() - left - rightPad, kH), Qt::AlignVCenter | Qt::AlignLeft, text);
            p.setRenderHint(QPainter::Antialiasing, false);
        }
        if (hasOption) {
            const QRect box = option_box(i);
            const bool optionOn = it.enabled && it.optionEnabled;
            p.setPen(QPen(optionOn ? (classic ? QColor(187, 187, 187) : theme_color("handle")) : (classic ? QColor(110, 110, 110) : theme_color("disabled")), 1.0));
            p.setBrush(Qt::NoBrush);
            p.drawRect(box.adjusted(0, 0, -1, -1));
        }
        if (!it.sub.isEmpty()) {
            const int right = r.right() - (hasOption ? 2 : 0);
            const int cy = r.top() + 8;
            p.setPen(Qt::NoPen);
            p.setBrush(ink);
            p.drawPolygon(QPolygon({QPoint(right - 12, cy - 3), QPoint(right - 8, cy), QPoint(right - 12, cy + 3)}));
        }
    }
}

void MarkingMenu::hideEvent(QHideEvent* e) {
    qApp->removeEventFilter(this);
    releaseMouse();
    update_menu_overlays(window());
    QWidget::hideEvent(e);
    deleteLater();
}

void MarkingMenu::mouseMoveEvent(QMouseEvent* e) {
    QPoint pos = e->position().toPoint();
    const QPoint movement = (hotbox_zone_ || center_list_) && !has_back_ ? e->globalPosition().toPoint() - opening_point_ : pos - center_;
    if (movement.manhattanLength() > 8) dragged_ = true;
    if (has_back_ && (pos - back_).manhattanLength() < 9) {
        back_to_parent();
        return;
    }
    const int h = item_at(pos, e->buttons() != Qt::NoButton);
    const bool repaint = h != hover_ || (hotbox_zone_ && pos != cursor_);
    hover_ = h;
    cursor_ = pos;
    int tip_i = h;
    if (tip_i < 0)
        for (int i = 0; i < rects_.size(); ++i)
            if (rects_[i].contains(pos)) { tip_i = i; break; }
    if (tip_i >= 0 && (items_[tip_i].option || items_[tip_i].optionBox) && !items_[tip_i].optionEnabled && option_box(tip_i).adjusted(-4, -6, 6, 6).contains(pos))
        setToolTip(items_[tip_i].optionTip);
    else if (tip_i >= 0 && !items_[tip_i].tip.isEmpty()) setToolTip(items_[tip_i].tip);
    else setToolTip(QString());
    if (repaint) update();
    // On a submenu's own item, its menu opens there once the pointer rests on it, so the list under a compass
    // item can still be reached by passing over it, as in the reference.
    if (h >= 0 && !items_[h].sub.isEmpty() && rects_[h].contains(pos)) {
        if (sub_pending_ != h) {
            sub_pending_ = h;
            sub_timer_->start();
        }
    } else {
        sub_pending_ = -1;
        sub_timer_->stop();
    }
}

void MarkingMenu::mouseReleaseEvent(QMouseEvent* e) {
    QPoint pos = e->position().toPoint();
    const bool opening_click = (hotbox_zone_ || center_list_) && !has_back_ && !dragged_
        && (e->globalPosition().toPoint() - opening_point_).manhattanLength() <= 8;
    const int i = opening_click ? -1 : (pos == cursor_ ? hover_ : item_at(pos, true));
    qint64 held = QDateTime::currentMSecsSinceEpoch() - opened_ms_;
    // A quick click leaves the menu open for a second click.
    if (!held_ && i < 0 && !dragged_ && held < 400) return;
    if (held_ && e->button() != Qt::RightButton) return;
    if (held_ && i >= 0 && !items_[i].sub.isEmpty()) {
        pick(-1);
        return;
    }
    pick(i, i >= 0 && (items_[i].option || items_[i].optionBox) && option_box(i).adjusted(-4, -6, 6, 6).contains(pos));
}

void MarkingMenu::mousePressEvent(QMouseEvent* e) {
    QPoint pos = e->position().toPoint();
    if (!rect().contains(pos)) {
        pick(-1, false);
        return;
    }
    dragged_ = true;
}

bool MarkingMenu::eventFilter(QObject* object, QEvent* e) {
    if (e->type() == QEvent::KeyPress && static_cast<QKeyEvent*>(e)->key() == Qt::Key_Escape) {
        pick(-1, false);
        return true;
    }
    if (e->type() == QEvent::ApplicationDeactivate || (e->type() == QEvent::WindowDeactivate && object == window()))
        pick(-1, false);
    return false;
}

void MarkingMenu::keyReleaseEvent(QKeyEvent* e) {
    if (auto* owner = parentWidget(); owner && e->key() == Qt::Key_Space && !e->isAutoRepeat()) {
        pick(-1, false);
        QCoreApplication::sendEvent(owner, e);
        return;
    }
    QWidget::keyReleaseEvent(e);
}

} // namespace az
