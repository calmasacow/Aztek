// Graph Editor toolbar icons, drawn from scratch with QPainter in the reference's visual language.
#include <QFont>
#include "icons.h"
#include <QIcon>
#include <QPainter>
#include <QPainterPath>
#include <QPixmap>
#include <QPolygonF>

namespace az {

namespace {

const QColor kLight(212, 212, 212);
const QColor kOrange(225, 114, 58);
const QColor kOrangeDark(160, 74, 35);
const QColor kDark(36, 36, 36);

void keyBox(QPainter& p, double x, double y, double s = 3.4, bool orange = true) {
    p.setPen(QPen(kDark, 1.0));
    p.setBrush(orange ? kOrange : kLight);
    p.drawRect(QRectF(x - s / 2, y - s / 2, s, s));
}

void curveLine(QPainter& p, std::initializer_list<QPointF> pts, const QColor& c, double w = 1.7) {
    QPolygonF poly;
    for (const QPointF& q : pts) poly << q;
    p.setPen(QPen(c, w, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
    p.setBrush(Qt::NoBrush);
    p.drawPolyline(poly);
}

void letterGlyph(QPainter& p, const QRectF& r, const QString& text, const QColor& c) {
    QFont f;
    f.setPixelSize(9);
    f.setBold(true);
    p.setFont(f);
    p.setPen(c);
    p.drawText(r, Qt::AlignCenter, text);
}

} // namespace

QPixmap graph_icon_pixmap(const QString& kind, bool dim) {
    QPixmap pm(24, 24);
    pm.fill(Qt::transparent);
    QPainter p(&pm);
    p.setRenderHint(QPainter::Antialiasing, true);
    const QColor light = dim ? QColor(122, 122, 122) : kLight;
    const QColor orange = dim ? QColor(125, 89, 72) : kOrange;
    const QColor odark = dim ? QColor(96, 72, 62) : kOrangeDark;
    auto penL = [&](double w = 1.6) { p.setPen(QPen(light, w, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin)); };
    auto penO = [&](double w = 1.8) { p.setPen(QPen(orange, w, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin)); };
    auto key = [&](double x, double y, double s = 3.6, bool o = true) {
        p.setPen(QPen(kDark, 1.0));
        p.setBrush(dim ? (o ? QColor(125, 89, 72) : light) : (o ? orange : light));
        p.drawRect(QRectF(x - s / 2, y - s / 2, s, s));
    };

    if (kind == "move_key") {
        penL(1.5);
        p.drawLine(QPointF(3, 15), QPointF(21, 15));
        penO(2.6);
        p.drawLine(QPointF(11, 7), QPointF(11, 21));
        penL(1.5);
        p.drawLine(QPointF(5, 10), QPointF(17, 10));
        p.setBrush(light);
        p.drawPolygon(QPolygonF({QPointF(17, 7.5), QPointF(21.5, 10), QPointF(17, 12.5)}));
    } else if (kind == "insert_key") {
        penL(1.6);
        p.drawLine(QPointF(7, 4), QPointF(7, 20));
        penO(2.6);
        p.drawLine(QPointF(17, 4), QPointF(17, 20));
        penL(1.4);
        p.drawLine(QPointF(2, 12), QPointF(5, 12));
        p.drawLine(QPointF(19, 12), QPointF(22, 12));
        p.setBrush(orange);
        p.setPen(Qt::NoPen);
        p.drawEllipse(QPointF(12, 12), 1.4, 1.4);
    } else if (kind == "lattice") {
        for (int ix = 0; ix < 4; ++ix)
            for (int iy = 0; iy < 4; ++iy) {
                double x = 5 + ix * 4.6, y = 5 + iy * 4.6;
                p.setPen(QPen(light.darker(150), 1, Qt::DotLine));
                if (ix < 3) p.drawLine(QPointF(x, y), QPointF(x + 4.6, y));
                if (iy < 3) p.drawLine(QPointF(x, y), QPointF(x, y + 4.6));
                key(x, y, 2.8, (ix + iy) % 2 == 0);
            }
    } else if (kind == "region") {
        p.setPen(QPen(orange, 1.7, Qt::DashLine));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4, 4, 14, 13));
        p.setPen(QPen(light, 1.2));
        p.setBrush(light);
        p.drawPolygon(QPolygonF({QPointF(12, 11), QPointF(21, 15), QPointF(16.5, 16.5), QPointF(14.5, 21)}));
    } else if (kind == "retime") {
        penL(1.8);
        p.drawLine(QPointF(4, 5), QPointF(20, 5));
        penO(2.0);
        p.drawLine(QPointF(6, 9), QPointF(6, 20));
        p.drawLine(QPointF(12, 9), QPointF(12, 20));
        p.drawLine(QPointF(18, 9), QPointF(18, 20));
    } else if (kind == "frame_all") {
        penO(1.8);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4, 4, 16, 16));
        penL(1.1);
        p.drawLine(QPointF(4, 8), QPointF(8, 8));
        p.drawLine(QPointF(8, 4), QPointF(8, 8));
        p.drawLine(QPointF(16, 20), QPointF(20, 16));
        p.drawLine(QPointF(16, 16), QPointF(20, 16));
    } else if (kind == "frame_playback") {
        penL(1.8);
        p.setBrush(Qt::NoBrush);
        p.drawLine(QPointF(3, 7), QPointF(3, 17));
        p.drawLine(QPointF(21, 7), QPointF(21, 17));
        p.drawLine(QPointF(3, 5), QPointF(7, 5));
        p.drawLine(QPointF(3, 19), QPointF(7, 19));
        p.drawLine(QPointF(17, 5), QPointF(21, 5));
        p.drawLine(QPointF(17, 19), QPointF(21, 19));
        penO(1.8);
        p.drawRect(QRectF(7, 4, 10, 16));
    } else if (kind == "center_time") {
        penL(1.7);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4, 4, 16, 16));
        p.drawLine(QPointF(3, 4), QPointF(3, 20));
        p.drawLine(QPointF(21, 4), QPointF(21, 20));
        penO(2.4);
        p.drawLine(QPointF(12, 3), QPointF(12, 21));
    } else if (kind == "auto_span" || kind == "auto_ease" || kind == "auto_mix" || kind == "auto_custom") {
        const QString glyph = kind == "auto_span" ? "A" : kind == "auto_ease" ? "E" : kind == "auto_mix" ? "M" : "C";
        penL(1.1);
        p.drawLine(QPointF(4, 5.5), QPointF(20, 5.5));
        key(4.5, 5.5, 3.0, false);
        key(9.5, 5.5, 3.0, false);
        key(14.5, 5.5, 3.0, false);
        key(19.5, 5.5, 3.0, false);
        penO(1.8);
        p.drawLine(QPointF(7, 7), QPointF(5, 17));
        p.drawLine(QPointF(12, 7), QPointF(10, 17));
        p.drawLine(QPointF(17, 7), QPointF(19, 17));
        p.setPen(QPen(light, 1.2));
        p.setBrush(Qt::NoBrush);
        p.drawArc(QRectF(7, 13, 10, 7), 200 * 16, 140 * 16);
        letterGlyph(p, QRectF(8, 14, 8, 7), glyph, light);
    } else if (kind == "spline") {
        curveLine(p, {{3.5, 18}, {8, 14}, {12, 13}, {16, 9}, {20, 5}}, orange);
        key(4, 18, 3.4, false);
        key(12, 13, 3.4, false);
        key(20, 5, 3.4, false);
    } else if (kind == "clamped") {
        curveLine(p, {{3, 15}, {7, 17}, {11, 10}, {15, 6}, {21, 7}}, orange);
        key(4, 15, 3.2, false);
        key(9, 14, 3.2, false);
        key(14, 8, 3.2, false);
        key(20, 7, 3.2, false);
    } else if (kind == "linear") {
        curveLine(p, {{4, 19}, {20, 5}}, orange);
        key(4, 19, 3.4, false);
        key(20, 5, 3.4, false);
    } else if (kind == "flat") {
        curveLine(p, {{4, 12}, {20, 12}}, orange);
        key(4.5, 12, 3.4, false);
        key(19.5, 12, 3.4, false);
    } else if (kind == "step") {
        curveLine(p, {{3, 19}, {9, 19}, {9, 12}, {15, 12}, {15, 6}, {21, 6}}, orange);
        key(4, 19, 3.0, false);
        key(15, 12, 3.0, false);
        key(20, 6, 3.0, false);
    } else if (kind == "plateau") {
        curveLine(p, {{3, 17}, {6, 8}, {12, 7}, {18, 8}, {21, 17}}, orange);
        key(4, 17, 3.0, false);
        key(12, 7, 3.0, false);
        key(20, 17, 3.0, false);
    } else if (kind == "default_in" || kind == "default_out") {
        p.setPen(QPen(light, 1.2));
        p.setBrush(QColor(70, 70, 70));
        p.drawRoundedRect(QRectF(3, 3, 18, 7), 1.2, 1.2);
        letterGlyph(p, QRectF(4, 3, 16, 7), kind == "default_in" ? "in" : "out", light);
        penO(1.7);
        p.drawLine(QPointF(8, 10), QPointF(5, 19));
        p.drawLine(QPointF(12, 10), QPointF(12, 20));
        p.drawLine(QPointF(16, 10), QPointF(19, 19));
        key(12, 20, 2.8, false);
    } else if (kind == "buffer_snapshot") {
        curveLine(p, {{3, 8}, {7, 5}, {11, 9}, {15, 5}, {21, 7}}, light, 1.5);
        curveLine(p, {{3, 20}, {7, 14}, {12, 13}, {17, 16}, {21, 20}}, orange, 1.8);
        p.setPen(QPen(light, 1.4));
        p.setBrush(light);
        p.drawLine(QPointF(12, 7), QPointF(12, 15));
        p.drawPolygon(QPolygonF({QPointF(9.5, 13), QPointF(14.5, 13), QPointF(12, 16.5)}));
    } else if (kind == "buffer_swap") {
        curveLine(p, {{3, 7}, {7, 5}, {11, 8}, {15, 5}, {21, 6}}, light, 1.5);
        curveLine(p, {{3, 20}, {8, 15}, {13, 14}, {17, 17}, {21, 20}}, orange, 1.8);
        p.setPen(QPen(orange, 1.6));
        p.setBrush(orange);
        p.drawLine(QPointF(12, 16), QPointF(12, 6));
        p.drawPolygon(QPolygonF({QPointF(9.5, 9), QPointF(14.5, 9), QPointF(12, 5.5)}));
        p.setPen(QPen(light, 1.4));
        p.setBrush(light);
        p.drawPolygon(QPolygonF({QPointF(8, 8), QPointF(12, 11), QPointF(16, 8), QPointF(12, 10)}));
    } else if (kind == "break_tangents") {
        curveLine(p, {{4, 6}, {12, 19}, {20, 6}}, orange, 1.7);
        key(4, 6, 3.2, false);
        key(20, 6, 3.2, false);
        key(12, 19, 3.2, true);
    } else if (kind == "unify_tangents") {
        curveLine(p, {{4, 5}, {12, 12}, {20, 19}}, orange, 1.7);
        key(4, 5, 3.2, false);
        key(12, 12, 3.4, true);
        key(20, 19, 3.2, false);
    } else if (kind == "free_length") {
        curveLine(p, {{4, 5}, {9, 11}, {19, 12}}, orange, 1.7);
        key(4, 5, 3.2, false);
        key(9, 11, 3.2, true);
        p.setPen(QPen(orange, 1.7));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(16, 9, 6, 6));
    } else if (kind == "lock_length") {
        curveLine(p, {{4, 5}, {9, 11}, {17, 12}}, orange, 1.7);
        key(4, 5, 3.2, false);
        key(9, 11, 3.2, true);
        p.setPen(QPen(light, 1.5));
        p.setBrush(light);
        p.drawArc(QRectF(15, 6, 6, 6), 0, 180 * 16);
        p.setBrush(QColor(110, 110, 110));
        p.drawRoundedRect(QRectF(14, 9, 8, 7), 1.5, 1.5);
        p.setPen(QPen(kDark, 1.2));
        p.drawLine(QPointF(18, 12), QPointF(18, 14));
    } else if (kind == "autoload") {
        p.setPen(QPen(orange, 1.8));
        p.setBrush(orange);
        p.drawRoundedRect(QRectF(3, 4, 18, 16), 1.5, 1.5);
        p.setPen(Qt::NoPen);
        p.setBrush(QColor(237, 237, 237));
        p.drawRect(QRectF(4, 5, 16, 5));
        p.setBrush(QColor(100, 100, 100));
        for (double x : {6.0, 8.5, 11.0}) p.drawEllipse(QPointF(x, 7.5), 0.9, 0.9);
        p.setPen(QPen(light, 1.7));
        p.setBrush(Qt::NoBrush);
        p.drawArc(QRectF(8, 11, 8, 7), 30 * 16, 170 * 16);
        p.drawArc(QRectF(8, 12, 8, 7), 210 * 16, 150 * 16);
        p.setBrush(light);
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({QPointF(8.5, 14), QPointF(11, 12.5), QPointF(10.5, 15)}));
        p.drawPolygon(QPolygonF({QPointF(15.5, 16), QPointF(13, 17.5), QPointF(13.5, 15)}));
    } else if (kind == "drag_unconstrained" || kind == "drag_x" || kind == "drag_y") {
        penL(1.4);
        for (int i = 0; i < 4; ++i) {
            if (kind == "drag_x" && (i == 1 || i == 3)) continue;
            if (kind == "drag_y" && (i == 0 || i == 2)) continue;
            p.save();
            p.translate(12, 12);
            p.rotate(i * 90);
            p.drawLine(QPointF(0, -4), QPointF(0, -9));
            p.drawLine(QPointF(-2.5, -6.5), QPointF(0, -9.5));
            p.drawLine(QPointF(2.5, -6.5), QPointF(0, -9.5));
            p.restore();
        }
        key(12, 12, 4.4, true);
        if (kind != "drag_y") {
            p.setPen(QPen(orange, 1.2));
            p.drawLine(QPointF(7, 12), QPointF(12, 12));
            p.drawLine(QPointF(12, 12), QPointF(17, 12));
        }
        if (kind != "drag_x") {
            p.setPen(QPen(orange, 1.2));
            p.drawLine(QPointF(12, 7), QPointF(12, 12));
            p.drawLine(QPointF(12, 12), QPointF(12, 17));
        }
    } else if (kind == "time_snap") {
        penL(1.8);
        p.setBrush(Qt::NoBrush);
        p.drawArc(QRectF(4, 3, 12, 13), 40 * 16, 280 * 16);
        p.drawLine(QPointF(4, 12), QPointF(4, 15));
        p.drawLine(QPointF(16, 12), QPointF(16, 15));
        penO(1.8);
        p.drawLine(QPointF(10, 17), QPointF(10, 20));
        p.drawLine(QPointF(10, 20), QPointF(21, 20));
        p.drawLine(QPointF(14, 16), QPointF(14, 20));
        p.drawLine(QPointF(18, 16), QPointF(18, 20));
        p.drawLine(QPointF(21, 16), QPointF(21, 20));
    } else if (kind == "value_snap") {
        penL(1.8);
        p.setBrush(Qt::NoBrush);
        p.drawArc(QRectF(3, 4, 13, 12), 90 * 16, 270 * 16);
        p.drawLine(QPointF(6, 4), QPointF(9, 4));
        p.drawLine(QPointF(6, 16), QPointF(9, 16));
        penO(1.8);
        p.drawLine(QPointF(15, 10), QPointF(20, 10));
        p.drawLine(QPointF(20, 10), QPointF(20, 21));
        p.drawLine(QPointF(16, 14), QPointF(20, 14));
        p.drawLine(QPointF(16, 18), QPointF(20, 18));
    } else if (kind == "view_absolute") {
        penL(1.6);
        p.drawLine(QPointF(4, 4), QPointF(4, 20));
        p.drawLine(QPointF(4, 20), QPointF(21, 20));
        curveLine(p, {{4, 17}, {9, 12}, {14, 11}, {20, 5}}, orange, 1.8);
        curveLine(p, {{4, 7}, {10, 14}, {16, 17}, {21, 18}}, light, 1.4);
        key(9, 12, 3.0, true);
        key(16, 8, 3.0, true);
    } else if (kind == "view_stacked") {
        penL(1.6);
        p.drawLine(QPointF(4, 4), QPointF(4, 21));
        p.drawLine(QPointF(4, 21), QPointF(21, 21));
        curveLine(p, {{5, 16}, {9, 14}, {13, 17}, {19, 15}}, orange, 1.5);
        curveLine(p, {{5, 11}, {9, 10}, {13, 13}, {19, 11}}, light, 1.4);
        curveLine(p, {{5, 7}, {9, 5}, {13, 8}, {19, 6}}, orange, 1.4);
    } else if (kind == "view_normalized") {
        penL(1.6);
        p.drawLine(QPointF(4, 4), QPointF(4, 21));
        p.drawLine(QPointF(4, 21), QPointF(21, 21));
        curveLine(p, {{4, 21}, {9, 14}, {14, 12}, {20, 4}}, orange, 1.7);
        curveLine(p, {{4, 6}, {10, 13}, {15, 18}, {21, 20}}, light, 1.5);
        key(14, 12, 2.8, true);
    } else if (kind == "pre_cycle") {
        curveLine(p, {{3, 18}, {6, 13}, {9, 18}}, orange, 1.7);
        p.setPen(QPen(light, 1.3, Qt::DashLine));
        p.drawLine(QPointF(11, 4), QPointF(11, 12));
        curveLine(p, {{13, 18}, {16, 8}, {20, 8}, {22, 12}}, orange, 1.8);
        key(20, 8, 3.0, true);
    } else if (kind == "pre_cycle_offset") {
        curveLine(p, {{3, 19}, {6, 15}, {9, 17}}, orange, 1.7);
        p.setPen(QPen(light, 1.3, Qt::DashLine));
        p.drawLine(QPointF(11, 4), QPointF(11, 12));
        curveLine(p, {{13, 16}, {16, 12}, {19, 7}, {22, 5}}, orange, 1.8);
        key(20, 6, 3.0, true);
    } else if (kind == "post_cycle") {
        p.setPen(QPen(light, 1.3, Qt::DashLine));
        p.drawLine(QPointF(10, 4), QPointF(10, 12));
        curveLine(p, {{3, 8}, {7, 8}, {10, 12}, {13, 18}}, orange, 1.8);
        curveLine(p, {{14, 18}, {17, 9}, {21, 9}}, orange, 1.8);
        key(13, 18, 3.0, true);
    } else if (kind == "post_cycle_offset") {
        p.setPen(QPen(light, 1.3, Qt::DashLine));
        p.drawLine(QPointF(10, 4), QPointF(10, 12));
        curveLine(p, {{3, 17}, {7, 17}, {10, 14}, {13, 12}}, orange, 1.8);
        curveLine(p, {{13, 12}, {17, 8}, {21, 5}}, orange, 1.8);
        key(13, 12, 3.0, true);
    } else {
        curveLine(p, {{3, 18}, {8, 10}, {14, 14}, {21, 5}}, orange);
        key(4, 18); key(21, 5);
    }
    p.end();
    return pm;
}

QIcon graph_icon(const QString& kind, bool dim) {
    return themed_icon([kind, dim](const QSize& size) {
        QPixmap pm = graph_icon_pixmap(kind, dim);
        return pm.size() == size ? pm : pm.scaled(size, Qt::KeepAspectRatio, Qt::SmoothTransformation);
    });
}

} // namespace az
