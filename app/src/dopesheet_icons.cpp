// Dope Sheet toolbar and menu icons, drawn from scratch with QPainter in the reference's visual language.
#include "dopesheet.h"
#include "icons.h"

#include <QPainter>
#include <QPainterPath>
#include <QPixmap>
#include <QPolygonF>

namespace az {

namespace {
const QColor kLight(208, 208, 208);
const QColor kMid(158, 158, 158);
const QColor kDark(34, 34, 34);
const QColor kOrange(232, 119, 59);
const QColor kOrangeDim(120, 84, 68);
const QColor kCyan(84, 174, 200);

void windowFrame(QPainter& p, const QColor& body, const QColor& title, bool dim) {
    p.setPen(QPen(dim ? QColor(92, 92, 92) : QColor(178, 178, 178), 1.2));
    p.setBrush(body);
    p.drawRect(QRectF(3, 4, 18, 17));
    p.setPen(Qt::NoPen);
    p.setBrush(title);
    p.drawRect(QRectF(4.5, 5.5, 15, 5));
    p.setBrush(dim ? QColor(88, 60, 48) : QColor(235, 235, 235));
    for (double x : {7.0, 10.5, 14.0}) p.drawRect(QRectF(x, 7.0, 1.8, 1.8));
}

QPolygonF arrowCursor(double x, double y, double s) {
    QPolygonF a;
    a << QPointF(x, y) << QPointF(x, y + 17 * s) << QPointF(x + 4.4 * s, y + 12.5 * s)
      << QPointF(x + 7.6 * s, y + 19 * s) << QPointF(x + 10.5 * s, y + 17.6 * s)
      << QPointF(x + 7.3 * s, y + 11.4 * s) << QPointF(x + 13 * s, y + 11.2 * s);
    return a;
}
} // namespace

QPixmap dope_icon_pixmap(const QString& kind, bool dim) {
    QPixmap pm(24, 24);
    pm.fill(Qt::transparent);
    QPainter p(&pm);
    p.setRenderHint(QPainter::Antialiasing, true);
    const QColor light = dim ? QColor(112, 112, 112) : kLight;
    const QColor mid = dim ? QColor(92, 92, 92) : kMid;
    const QColor orange = dim ? kOrangeDim : kOrange;
    const QColor cyan = dim ? QColor(82, 108, 118) : kCyan;
    auto pen = [&](const QColor& c, double w = 1.6, Qt::PenStyle style = Qt::SolidLine) {
        p.setPen(QPen(c, w, style, Qt::RoundCap, Qt::RoundJoin));
    };

    if (kind == "select_tool" || kind == "select_keys") {
        if (kind == "select_keys") {
            pen(orange, 1.6, Qt::DashLine);
            p.setBrush(Qt::NoBrush);
            p.drawRect(QRectF(7, 3, 15, 15));
        }
        QPolygonF a = arrowCursor(kind == "select_keys" ? 5.5 : 7.5, kind == "select_keys" ? 6.5 : 3.5, 0.9);
        p.setPen(QPen(QColor(55, 55, 55), 1.0));
        p.setBrush(light);
        p.drawPolygon(a);
        p.setPen(QPen(QColor(90, 90, 90), 0.8));
        p.drawLine(QPointF(8.5, 9), QPointF(8.5, 16));
    } else if (kind == "move_tool" || kind == "move_keys") {
        p.setPen(Qt::NoPen);
        p.setBrush(cyan);
        p.drawPolygon(QPolygonF({QPointF(12, 2.5), QPointF(15, 6), QPointF(9, 6)}));
        p.drawPolygon(QPolygonF({QPointF(12, 21.5), QPointF(15, 18), QPointF(9, 18)}));
        p.drawPolygon(QPolygonF({QPointF(2.5, 12), QPointF(6, 9), QPointF(6, 15)}));
        p.drawPolygon(QPolygonF({QPointF(21.5, 12), QPointF(18, 9), QPointF(18, 15)}));
        p.setPen(QPen(QColor(65, 65, 65), 1.0));
        p.setBrush(light);
        p.drawRoundedRect(QRectF(7.5, 7.5, 9, 9), 1.0, 1.0);
    } else if (kind == "scale_tool" || kind == "scale_keys") {
        pen(cyan, 1.7, Qt::DashLine);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(9.5, 2.5, 12, 12));
        pen(orange, 1.5);
        p.drawLine(QPointF(8.5, 8.5), QPointF(15.5, 8.5));
        p.drawLine(QPointF(8.5, 8.5), QPointF(8.5, 15.5));
        p.setPen(QPen(QColor(65, 65, 65), 1.0));
        p.setBrush(light);
        p.drawRect(QRectF(4, 13, 8, 8));
    } else if (kind == "insert_keys" || kind == "insert_key") {
        p.setPen(Qt::NoPen);
        p.setBrush(light);
        p.drawRoundedRect(QRectF(7.5, 2.5, 3, 19), 1.0, 1.0);
        p.setBrush(orange);
        p.drawRoundedRect(QRectF(13.5, 2.5, 3, 19), 1.0, 1.0);
        pen(mid, 1.6);
        p.drawLine(QPointF(2, 11.5), QPointF(6, 11.5));
        p.drawLine(QPointF(11, 11.5), QPointF(12.5, 11.5));
        p.drawLine(QPointF(18, 11.5), QPointF(22, 11.5));
    } else if (kind == "move_nearest") {
        p.setPen(Qt::NoPen);
        p.setBrush(light);
        p.drawRoundedRect(QRectF(6, 3, 2.6, 18), 0.8, 0.8);
        p.setBrush(orange);
        p.drawRoundedRect(QRectF(10, 3, 2.6, 18), 0.8, 0.8);
        pen(light, 1.7);
        p.drawLine(QPointF(17, 6), QPointF(17, 19));
        p.setBrush(light);
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({QPointF(17, 3.5), QPointF(20, 8), QPointF(14, 8)}));
        p.drawPolygon(QPolygonF({QPointF(17, 21.5), QPointF(20, 17), QPointF(14, 17)}));
        pen(mid, 1.4);
        p.drawLine(QPointF(15, 12), QPointF(22, 12));
    } else if (kind == "frame_all") {
        pen(orange, 1.8);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4, 4, 16, 16));
    } else if (kind == "frame_playback") {
        pen(light, 1.6);
        p.setBrush(Qt::NoBrush);
        p.drawLine(QPointF(4, 5), QPointF(4, 19));
        p.drawLine(QPointF(4, 5), QPointF(6.5, 5));
        p.drawLine(QPointF(4, 19), QPointF(6.5, 19));
        p.drawLine(QPointF(20, 5), QPointF(20, 19));
        p.drawLine(QPointF(20, 5), QPointF(17.5, 5));
        p.drawLine(QPointF(20, 19), QPointF(17.5, 19));
        pen(orange, 1.8);
        p.drawRect(QRectF(8, 4, 8, 16));
    } else if (kind == "center_time") {
        pen(light, 1.6);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4, 4, 16, 16));
        pen(orange, 2.6);
        p.drawLine(QPointF(12, 2), QPointF(12, 22));
    } else if (kind == "hierarchy") {
        p.setPen(Qt::NoPen);
        p.setBrush(orange);
        p.drawRect(QRectF(3, 4, 11, 5));
        pen(orange, 1.8);
        p.drawLine(QPointF(6, 9), QPointF(6, 18));
        p.drawLine(QPointF(6, 18), QPointF(11, 18));
        pen(mid, 1.5);
        p.drawLine(QPointF(13, 12), QPointF(21, 20));
        p.drawLine(QPointF(13, 20), QPointF(21, 12));
        p.drawLine(QPointF(16, 13), QPointF(19, 13));
        p.drawLine(QPointF(18, 14), QPointF(19, 13));
    } else if (kind == "autoload" || kind == "load") {
        windowFrame(p, kind == "autoload" ? orange : orange, kind == "autoload" ? QColor(215, 215, 215) : QColor(135, 135, 135), dim);
        if (kind == "autoload") {
            pen(dim ? QColor(112, 112, 112) : QColor(105, 105, 105), 2.0);
            p.setBrush(Qt::NoBrush);
            p.drawArc(QRectF(8, 11, 8, 8), 35 * 16, 150 * 16);
            p.drawArc(QRectF(8, 11, 8, 8), 215 * 16, 150 * 16);
            p.setPen(Qt::NoPen);
            p.setBrush(dim ? QColor(112, 112, 112) : QColor(120, 120, 120));
            p.drawPolygon(QPolygonF({QPointF(8.5, 15), QPointF(11, 13.5), QPointF(10.5, 16)}));
            p.drawPolygon(QPolygonF({QPointF(15.5, 17), QPointF(13, 18.5), QPointF(13.5, 16)}));
        } else {
            pen(dim ? QColor(100, 100, 100) : QColor(130, 130, 130), 1.8);
            p.setBrush(Qt::NoBrush);
            p.drawLine(QPointF(12, 12), QPointF(12, 18));
            p.drawLine(QPointF(12, 18), QPointF(9, 15));
            p.drawLine(QPointF(12, 18), QPointF(15, 15));
        }
    } else if (kind == "time_snap") {
        pen(light, 1.8);
        p.setBrush(Qt::NoBrush);
        p.drawArc(QRectF(3, 2, 13, 14), 35 * 16, 285 * 16);
        p.drawLine(QPointF(3, 12), QPointF(3, 16));
        p.drawLine(QPointF(16, 12), QPointF(16, 16));
        pen(orange, 1.8);
        p.drawLine(QPointF(12, 16), QPointF(12, 21));
        p.drawLine(QPointF(9, 21), QPointF(22, 21));
        for (double x : {12.0, 15.0, 18.0, 21.0}) p.drawLine(QPointF(x, 15), QPointF(x, 21));
    } else if (kind == "open_graph") {
        windowFrame(p, orange, QColor(213, 213, 213), dim);
        pen(dim ? QColor(110, 110, 110) : QColor(150, 150, 150), 1.7);
        p.setBrush(Qt::NoBrush);
        QPainterPath path;
        path.moveTo(6, 17);
        path.cubicTo(9, 17, 9, 11, 12, 11);
        path.cubicTo(15, 11, 15, 16, 18, 14);
        p.drawPath(path);
    } else if (kind == "open_dope") {
        windowFrame(p, dim ? QColor(86, 65, 54) : orange, dim ? QColor(105, 105, 105) : QColor(213, 213, 213), dim);
        pen(dim ? QColor(72, 56, 48) : QColor(150, 150, 150), 1.2, Qt::DashLine);
        p.setBrush(Qt::NoBrush);
        p.drawLine(QPointF(6, 13), QPointF(18, 13));
        p.drawLine(QPointF(6, 17), QPointF(18, 17));
        for (double x : {8.0, 12.0, 16.0}) p.drawLine(QPointF(x, 11.5), QPointF(x, 18.5));
    } else if (kind == "open_time") {
        windowFrame(p, orange, QColor(213, 213, 213), dim);
        p.setPen(QPen(dim ? QColor(110, 110, 110) : QColor(150, 150, 150), 1.7));
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QPointF(12, 15), 4.5, 4.5);
        p.drawLine(QPointF(12, 15), QPointF(12, 12.2));
        p.drawLine(QPointF(12, 15), QPointF(14.2, 16.2));
    } else if (kind == "channel_set") {
        p.setPen(QPen(kLight, 1.2));
        p.setBrush(QColor(72, 72, 72));
        p.drawRect(QRectF(4, 4, 16, 16));
        pen(orange, 1.8);
        p.drawLine(QPointF(7, 9), QPointF(17, 9));
        p.drawLine(QPointF(7, 15), QPointF(17, 15));
    } else {
        pen(orange, 1.8);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4, 4, 16, 16));
    }
    p.end();
    return pm;
}

QIcon dope_icon(const QString& kind, bool dim) {
    return themed_icon([kind, dim](const QSize& size) {
        QPixmap pm = dope_icon_pixmap(kind, dim);
        return pm.size() == size ? pm : pm.scaled(size, Qt::KeepAspectRatio, Qt::SmoothTransformation);
    });
}

} // namespace az
