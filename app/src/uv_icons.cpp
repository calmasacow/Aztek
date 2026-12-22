// UV Editor toolbar, UV Toolkit and menu icons, drawn from scratch with QPainter in the reference's visual language.
#include "uv_icons.h"
#include "icons.h"

#include <QFont>
#include <QPainter>
#include <QPainterPath>
#include <QPixmap>
#include <QPolygonF>

namespace az {

namespace {

const QColor kLight(208, 208, 208);
const QColor kGrey(155, 155, 155);
const QColor kGreen(95, 173, 136);
const QColor kGreenDark(58, 120, 92);
const QColor kDark(43, 43, 43);
const QColor kBlueFill(82, 133, 166);

void glyphText(QPainter& p, const QRectF& r, const QString& text, const QColor& c, double px = 6.0, bool bold = true) {
    QFont f;
    f.setPixelSize(qMax(4, int(px)));
    f.setBold(bold);
    p.setFont(f);
    p.setPen(c);
    p.drawText(r, Qt::AlignCenter, text);
}

void threeSquares(QPainter& p, const QColor& edge, const QColor& fillA, const QColor& fillB) {
    p.setPen(QPen(edge, 1.3));
    const QRectF a(3.5, 11.5, 7.5, 7.5);
    const QRectF b(11.0, 11.5, 7.5, 7.5);
    const QRectF c(11.0, 4.0, 7.5, 7.5);
    p.setBrush(fillA);
    p.drawRect(a);
    p.drawRect(b);
    p.setBrush(fillB);
    p.drawRect(c);
}

void mountain(QPainter& p, const QColor& c, bool dim, bool frame = true) {
    p.setPen(QPen(c, 1.5));
    p.setBrush(Qt::NoBrush);
    if (frame) p.drawRect(QRectF(5.0, 5.0, 14.0, 14.0));
    p.setPen(QPen(c, 1.3, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
    QPolygonF mount;
    mount << QPointF(7.2, 16.2) << QPointF(11.0, 10.2) << QPointF(14.2, 14.4) << QPointF(16.6, 12.2) << QPointF(18.0, 16.2);
    p.setBrush(dim ? QColor(70, 100, 88) : QColor(45, 78, 68));
    p.drawPolygon(mount);
    p.setPen(Qt::NoPen);
    p.setBrush(c);
    p.drawEllipse(QPointF(15.6, 8.2), 1.2, 1.2);
}

} // namespace

QPixmap uv_icon_pixmap(const QString& kind, int size, bool dim) {
    QPixmap pm(size, size);
    pm.fill(Qt::transparent);
    QPainter p(&pm);
    p.setRenderHint(QPainter::Antialiasing, true);
    p.scale(size / 24.0, size / 24.0);

    const QColor light = dim ? QColor(108, 108, 108) : kLight;
    const QColor grey = dim ? QColor(85, 85, 85) : kGrey;
    const QColor green = dim ? QColor(78, 104, 94) : kGreen;
    const QColor greenDark = dim ? QColor(55, 76, 69) : kGreenDark;
    const QColor blueFill = dim ? QColor(64, 88, 104) : kBlueFill;
    const QColor dark = kDark;
    auto pen = [&](const QColor& c, double w = 1.4) {
        p.setPen(QPen(c, w, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
    };

    if (kind == "wireframe") {
        threeSquares(p, light, blueFill.darker(135), blueFill);
    } else if (kind == "shaded") {
        threeSquares(p, green, greenDark, green);
    } else if (kind == "distortion") {
        threeSquares(p, green, light, green);
        p.setPen(QPen(blueFill.darker(140), 1.1));
        p.drawLine(QPointF(4.2, 18.4), QPointF(10.2, 12.4));
        p.setBrush(blueFill);
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({QPointF(11.6, 15.5), QPointF(18.0, 15.5), QPointF(18.0, 18.5)}));
    } else if (kind == "texture_borders") {
        pen(light, 1.3);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(3.5, 3.5, 17, 17));
        pen(green, 1.3);
        p.drawRect(QRectF(6.0, 6.0, 12, 12));
        p.setPen(Qt::NoPen);
        for (int ix = 0; ix < 2; ++ix)
            for (int iy = 0; iy < 2; ++iy) {
                p.setBrush((ix + iy) % 2 ? greenDark : green);
                p.drawRect(QRectF(8.2 + ix * 4.0, 8.2 + iy * 4.0, 3.3, 3.3));
            }
    } else if (kind == "shell_borders") {
        pen(light, 1.3);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(3.5, 3.5, 17, 17));
        pen(greenDark, 1.0);
        p.drawRect(QRectF(7.2, 7.2, 9.6, 9.6));
        p.drawLine(QPointF(12, 7.2), QPointF(12, 16.8));
        p.drawLine(QPointF(7.2, 12), QPointF(16.8, 12));
    } else if (kind == "grid") {
        p.setPen(QPen(light, 1.1));
        p.setBrush(Qt::NoBrush);
        for (int i = 0; i < 3; ++i)
            for (int j = 0; j < 3; ++j) {
                const QRectF r(4.5 + i * 5.3, 4.5 + j * 5.3, 4.5, 4.5);
                p.setBrush(blueFill.darker(120));
                p.drawRoundedRect(r, 0.8, 0.8);
            }
    } else if (kind == "isolate") {
        pen(light, 1.8);
        p.setBrush(Qt::NoBrush);
        for (int i = 0; i < 8; ++i) {
            const int start = i * 45 + 8;
            p.drawArc(QRectF(3.8, 3.8, 16.4, 16.4), start * 16, 26 * 16);
        }
        p.setPen(Qt::NoPen);
        p.setBrush(light);
        p.drawEllipse(QPointF(12, 12), 4.2, 4.2);
    } else if (kind == "snapshot") {
        p.setPen(QPen(light, 1.2));
        p.setBrush(light.lighter(108));
        p.drawRoundedRect(QRectF(3.5, 7.0, 17.0, 11.5), 1.4, 1.4);
        p.drawRect(QRectF(8.5, 5.2, 7.0, 2.6));
        p.setBrush(dark);
        p.setPen(QPen(light, 1.0));
        p.drawEllipse(QPointF(12, 12.8), 3.6, 3.6);
        p.setBrush(light);
        p.setPen(Qt::NoPen);
        p.drawEllipse(QPointF(12, 12.8), 1.5, 1.5);
        p.drawEllipse(QPointF(18.2, 8.7), 0.9, 0.9);
    } else if (kind == "display_image") {
        mountain(p, green, false, true);
    } else if (kind == "checker") {
        for (int i = 0; i < 4; ++i)
            for (int j = 0; j < 4; ++j) {
                p.setPen(Qt::NoPen);
                p.setBrush((i + j) % 2 ? QColor(48, 48, 48) : light);
                p.drawRect(QRectF(4.0 + i * 4.0, 4.0 + j * 4.0, 4.0, 4.0));
            }
    } else if (kind == "dim") {
        mountain(p, green, true, true);
        p.setPen(QPen(green, 1.1));
        p.setBrush(QColor(80, 100, 92, 120));
        p.drawRect(QRectF(5.0, 5.0, 14.0, 14.0));
    } else if (kind == "unfiltered") {
        p.setPen(Qt::NoPen);
        for (int i = 0; i < 2; ++i)
            for (int j = 0; j < 2; ++j) {
                p.setBrush((i + j) % 2 ? light : dark);
                p.drawRect(QRectF(4.0 + i * 4.0, 4.0 + j * 4.0, 4.0, 4.0));
            }
        p.setBrush(light);
        p.setPen(QPen(light, 1.2));
        p.setBrush(Qt::NoBrush);
        p.drawPolyline(QPolygonF({QPointF(4.0, 10.5), QPointF(14.5, 10.5), QPointF(18.0, 14.0), QPointF(18.0, 20.0)}));
        p.drawPolyline(QPolygonF({QPointF(18.0, 20.0), QPointF(14.0, 17.0), QPointF(10.0, 20.0)}));
        p.setBrush(light);
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({QPointF(18.0, 15.0), QPointF(15.8, 17.2), QPointF(18.0, 19.4)}));
    } else if (kind == "image_ratio") {
        pen(green, 1.5);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4.5, 5.5, 15.0, 13.0));
        p.setBrush(QColor(45, 78, 68));
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({QPointF(6.8, 16.2), QPointF(10.5, 10.4), QPointF(13.6, 14.2), QPointF(16.0, 12.0), QPointF(17.4, 16.2)}));
        p.setPen(QPen(green, 1.2));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(5.5, 5.5, 5.0, 5.0));
    } else if (kind == "pixel_snap") {
        pen(green, 2.2);
        p.setBrush(Qt::NoBrush);
        p.drawArc(QRectF(4.5, 5.5, 15.0, 15.0), 55 * 16, 245 * 16);
        p.setBrush(green);
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({QPointF(16.4, 5.2), QPointF(20.5, 8.4), QPointF(15.5, 10.6)}));
        p.setPen(QPen(green, 1.2));
        p.drawLine(QPointF(12, 9.2), QPointF(12, 14.8));
        p.drawLine(QPointF(9.2, 12), QPointF(14.8, 12));
    } else if (kind == "bake") {
        pen(green, 1.4);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4.5, 4.5, 15.0, 15.0));
        p.setPen(QPen(green, 1.1, Qt::DotLine));
        p.drawRect(QRectF(7.5, 7.5, 9.0, 9.0));
        p.setPen(QPen(green, 1.3));
        p.drawLine(QPointF(10.0, 10.0), QPointF(14.0, 14.0));
        p.drawLine(QPointF(14.0, 10.0), QPointF(10.0, 14.0));
    } else if (kind == "psd_update") {
        glyphText(p, QRectF(2.5, 6.0, 19.0, 12.0), "PSD", green, 6.2, true);
        p.setPen(QPen(green, 1.3));
        p.setBrush(Qt::NoBrush);
        p.drawLine(QPointF(4.0, 4.2), QPointF(4.0, 18.0));
        p.drawLine(QPointF(4.0, 18.0), QPointF(14.5, 18.0));
        p.setBrush(green);
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({QPointF(17.0, 15.0), QPointF(20.5, 17.0), QPointF(17.0, 19.0)}));
    } else if (kind == "channel_rgb" || kind == "channel_rgba" || kind == "channel_alpha") {
        p.setPen(QPen(green, 1.5));
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QPointF(12, 12), 8.4, 8.4);
        const QString txt = kind == "channel_rgb" ? "RGB" : kind == "channel_rgba" ? "RGBA" : "A";
        glyphText(p, QRectF(4.5, 8.5, 15.0, 7.0), txt, green, kind == "channel_rgba" ? 4.8 : 5.6, true);
    } else if (kind == "exposure") {
        p.setPen(QPen(light, 1.2));
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QPointF(12, 12), 9.0, 9.0);
        for (int i = 0; i < 6; ++i) {
            p.save();
            p.translate(12, 12);
            p.rotate(i * 60.0);
            p.setBrush(i % 2 ? light : QColor(125, 125, 125));
            p.setPen(QPen(light, 0.8));
            QPainterPath path;
            path.moveTo(0, 0);
            path.lineTo(-2.6, -7.8);
            path.lineTo(2.6, -7.8);
            path.closeSubpath();
            p.drawPath(path);
            p.restore();
        }
        p.setBrush(dark);
        p.setPen(Qt::NoPen);
        p.drawEllipse(QPointF(12, 12), 2.2, 2.2);
    } else if (kind == "gamma") {
        p.setPen(QPen(light, 1.2));
        p.setBrush(light);
        QPainterPath left;
        left.moveTo(12, 3.2);
        left.arcTo(QRectF(3.0, 3.2, 18.0, 17.6), 90, 180);
        left.closeSubpath();
        p.drawPath(left);
        p.setBrush(dark);
        p.drawEllipse(QPointF(12, 12), 4.6, 4.6);
    } else if (kind == "pipeline_on") {
        p.setPen(Qt::NoPen);
        p.setBrush(blueFill);
        p.drawRoundedRect(QRectF(2.5, 3.0, 19.0, 18.0), 1.5, 1.5);
        p.setPen(QPen(green, 1.4));
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QPointF(12, 12), 7.5, 7.5);
        glyphText(p, QRectF(5.0, 8.5, 14.0, 7.0), "ON", green, 5.6, true);
    } else if (kind == "tk_vertex") {
        pen(light, 1.4);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(5.5, 5.5, 13.0, 13.0));
        p.setPen(QPen(green, 1.2));
        p.setBrush(Qt::NoBrush);
        for (int ix = 0; ix < 2; ++ix)
            for (int iy = 0; iy < 2; ++iy) {
                const QPointF at(5.5 + ix * 13.0, 5.5 + iy * 13.0);
                p.setBrush(greenDark);
                p.drawRect(QRectF(at.x() - 1.6, at.y() - 1.6, 3.2, 3.2));
            }
    } else if (kind == "tk_edge") {
        pen(light, 1.4);
        p.setBrush(Qt::NoBrush);
        QPolygonF d;
        d << QPointF(12, 3.8) << QPointF(20.2, 12) << QPointF(12, 20.2) << QPointF(3.8, 12);
        p.drawPolygon(d);
        p.setPen(QPen(green, 1.4));
        p.drawLine(QPointF(12, 3.8), QPointF(20.2, 12));
        p.drawLine(QPointF(3.8, 12), QPointF(12, 20.2));
    } else if (kind == "tk_face") {
        p.setPen(QPen(light, 1.2));
        p.setBrush(QColor(190, 190, 190));
        QPolygonF top, left, right;
        top << QPointF(12, 3.5) << QPointF(20.0, 8.0) << QPointF(12, 12.5) << QPointF(4.0, 8.0);
        left << QPointF(4.0, 8.0) << QPointF(12, 12.5) << QPointF(12, 21.0) << QPointF(4.0, 16.5);
        right << QPointF(20.0, 8.0) << QPointF(12, 12.5) << QPointF(12, 21.0) << QPointF(20.0, 16.5);
        p.drawPolygon(top);
        p.setBrush(QColor(205, 205, 205));
        p.drawPolygon(left);
        p.setBrush(green);
        p.drawPolygon(right);
    } else if (kind == "tk_uv") {
        pen(green, 1.4);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(5.5, 5.5, 13.0, 13.0));
        p.setPen(Qt::NoPen);
        for (int ix = 0; ix < 2; ++ix)
            for (int iy = 0; iy < 2; ++iy) {
                p.setBrush((ix + iy) % 2 ? greenDark : blueFill);
                p.drawRect(QRectF(9.2 + ix * 3.0, 9.2 + iy * 3.0, 2.6, 2.6));
            }
        p.setPen(QPen(green, 1.2));
        p.setBrush(Qt::NoBrush);
        for (int ix = 0; ix < 2; ++ix)
            for (int iy = 0; iy < 2; ++iy) {
                const QPointF at(5.5 + ix * 13.0, 5.5 + iy * 13.0);
                p.setBrush(greenDark);
                p.drawRect(QRectF(at.x() - 1.6, at.y() - 1.6, 3.2, 3.2));
            }
    } else if (kind == "tk_uv_shell") {
        pen(green, 1.5);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4.5, 4.5, 15.0, 15.0));
        p.drawLine(QPointF(12, 4.5), QPointF(12, 19.5));
        p.drawLine(QPointF(4.5, 12), QPointF(19.5, 12));
    } else if (kind == "tk_symmetrize") {
        pen(green, 1.6);
        p.setBrush(Qt::NoBrush);
        p.drawLine(QPointF(12, 3.5), QPointF(12, 20.5));
        p.drawRect(QRectF(4.0, 6.0, 6.0, 6.0));
        p.setBrush(greenDark);
        p.drawRect(QRectF(14.0, 6.0, 6.0, 6.0));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4.0, 13.0, 6.0, 5.0));
        p.setBrush(green);
        p.drawRect(QRectF(14.0, 13.0, 6.0, 5.0));
    } else if (kind == "shrink_along_loop" || kind == "shrink" || kind == "grow" || kind == "grow_along_loop") {
        const bool grow = kind.startsWith("grow");
        const bool loop = kind.endsWith("loop");
        p.setPen(QPen(green, 1.4));
        p.setBrush(Qt::NoBrush);
        const double y = 10.0;
        if (loop) {
            p.drawLine(QPointF(3.0, y - 3.5), QPointF(3.0, y + 3.5));
            p.drawLine(QPointF(21.0, y - 3.5), QPointF(21.0, y + 3.5));
            p.drawLine(QPointF(3.0, y - 3.5), QPointF(21.0, y - 3.5));
            p.drawLine(QPointF(3.0, y + 3.5), QPointF(21.0, y + 3.5));
        } else {
            p.setPen(QPen(green, 1.3));
            for (int i = 0; i < 4; ++i)
                p.drawLine(QPointF(5.0 + i * 4.0, y + 4.2), QPointF(5.0 + i * 4.0, y + 6.5));
        }
        p.setPen(QPen(green, 1.6));
        p.drawLine(QPointF(5.0, y - 1.5), QPointF(19.0, y - 1.5));
        p.setPen(Qt::NoPen);
        p.setBrush(green);
        if (grow) {
            p.drawPolygon(QPolygonF({QPointF(21.0, y - 1.5), QPointF(16.0, y - 4.5), QPointF(16.0, y + 1.5)}));
            p.drawPolygon(QPolygonF({QPointF(3.0, y - 1.5), QPointF(8.0, y - 4.5), QPointF(8.0, y + 1.5)}));
        } else {
            p.drawPolygon(QPolygonF({QPointF(18.0, y - 1.5), QPointF(13.0, y - 4.5), QPointF(13.0, y + 1.5)}));
            p.drawPolygon(QPolygonF({QPointF(6.0, y - 1.5), QPointF(11.0, y - 4.5), QPointF(11.0, y + 1.5)}));
        }
    } else if (kind == "tk_pin" || kind == "tk_pin_invert" || kind == "tk_invert_pin" || kind == "tk_unpin" || kind == "tk_unpin_all") {
        p.setPen(QPen(light, 1.4));
        p.setBrush(Qt::NoBrush);
        p.drawLine(QPointF(8, 4), QPointF(16, 4));
        p.setBrush(light);
        p.drawRect(QRectF(9.5, 5, 5, 9));
        p.drawLine(QPointF(12, 14), QPointF(12, 20));
        if (kind == "tk_unpin" || kind == "tk_unpin_all" || kind == "tk_invert_pin" || kind == "tk_pin_invert") {
            p.setPen(QPen(green, 1.7));
            p.drawLine(QPointF(4, 4), QPointF(20, 20));
        }
        if (kind == "tk_invert_pin" || kind == "tk_pin_invert") {
            p.setPen(QPen(green, 1.3));
            p.drawLine(QPointF(15.0, 7.0), QPointF(20.0, 7.0));
            p.drawLine(QPointF(17.5, 4.5), QPointF(17.5, 9.5));
        }
        if (kind == "tk_unpin_all") {
            p.setPen(QPen(light, 1.2));
            for (int i = 0; i < 3; ++i) p.drawLine(QPointF(4.0, 8.0 + i * 4.0), QPointF(7.0, 8.0 + i * 4.0));
        }
    } else if (kind == "tk_reset") {
        pen(green, 1.8);
        p.setBrush(Qt::NoBrush);
        p.drawArc(QRectF(4.5, 5.0, 15.0, 15.0), 30 * 16, 280 * 16);
        p.setBrush(green);
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({QPointF(17.0, 3.0), QPointF(21.0, 7.5), QPointF(15.2, 8.0)}));
    } else if (kind == "uvset_create" || kind == "uvset_copy" || kind == "uvset_duplicate" || kind == "uvset_propagate") {
        auto page = [&](double x, double y, double w, double h, const QColor& c) {
            p.setPen(QPen(c, 1.0));
            p.setBrush(QColor(200, 200, 200));
            QPainterPath path;
            path.moveTo(x, y);
            path.lineTo(x + w - 2.2, y);
            path.lineTo(x + w, y + 2.2);
            path.lineTo(x + w, y + h);
            path.lineTo(x, y + h);
            path.closeSubpath();
            p.drawPath(path);
            p.setBrush(QColor(235, 235, 235));
            p.drawPolygon(QPolygonF({QPointF(x + w - 2.2, y), QPointF(x + w - 2.2, y + 2.2), QPointF(x + w, y + 2.2)}));
        };
        if (kind == "uvset_create") {
            page(5, 3, 10, 14, grey);
        } else if (kind == "uvset_copy") {
            page(8, 4, 10, 13, grey);
            page(4, 6, 10, 13, light);
        } else if (kind == "uvset_duplicate") {
            page(8, 3, 11, 12, grey);
            page(4, 7, 11, 12, light);
            p.setPen(Qt::NoPen);
            for (int ix = 0; ix < 2; ++ix)
                for (int iy = 0; iy < 2; ++iy) {
                    p.setBrush((ix + iy) % 2 ? green : greenDark);
                    p.drawRect(QRectF(10.2 + ix * 2.4, 11.2 + iy * 2.4, 2.0, 2.0));
                }
        } else {
            page(10, 4, 9, 10, grey);
            page(7, 6, 9, 10, light);
            page(4, 8, 9, 10, light);
            p.setPen(QPen(light, 1.6));
            p.drawLine(QPointF(15, 15), QPointF(21, 15));
            p.drawLine(QPointF(18, 12), QPointF(18, 18));
        }
    } else if (kind == "uvset_share" || kind == "uvset_select_shared") {
        p.setPen(QPen(light, 1.0));
        p.setBrush(QColor(195, 195, 195));
        p.drawRect(QRectF(4, 6, 9, 11));
        p.drawRect(QRectF(7, 4, 9, 11));
        p.setPen(Qt::NoPen);
        for (int ix = 0; ix < 2; ++ix)
            for (int iy = 0; iy < 2; ++iy) {
                p.setBrush((ix + iy) % 2 ? green : greenDark);
                p.drawRect(QRectF(8.6 + ix * 2.6, 7.0 + iy * 2.6, 2.2, 2.2));
            }
        if (kind == "uvset_share") {
            p.setPen(QPen(green, 1.4));
            p.setBrush(Qt::NoBrush);
            p.drawArc(QRectF(12.5, 10.0, 8.5, 8.5), 20 * 16, 220 * 16);
            p.setBrush(green);
            p.setPen(Qt::NoPen);
            p.drawPolygon(QPolygonF({QPointF(17.0, 9.0), QPointF(21.0, 12.0), QPointF(16.5, 13.5)}));
        } else {
            p.setPen(QPen(green, 1.4));
            p.setBrush(green);
            p.drawPolygon(QPolygonF({QPointF(15.0, 11.0), QPointF(21.0, 21.0), QPointF(18.3, 20.2), QPointF(16.6, 17.8), QPointF(14.6, 18.0)}));
        }
    } else if (kind == "uvset_link") {
        p.setPen(QPen(light, 1.0));
        p.setBrush(QColor(175, 175, 175));
        p.drawRect(QRectF(3.5, 4.5, 17.0, 15.0));
        p.setPen(Qt::NoPen);
        p.setBrush(QColor(90, 90, 90));
        p.drawRect(QRectF(5.0, 6.0, 14.0, 3.5));
        p.setBrush(green);
        p.drawRect(QRectF(5.5, 11.0, 13.0, 7.2));
    } else if (kind == "uvset_autoload") {
        mountain(p, green, false, true);
        p.setPen(QPen(light, 1.2));
        p.setBrush(dark);
        p.drawEllipse(QPointF(18.0, 18.0), 4.0, 4.0);
        p.setBrush(light);
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({QPointF(17.5, 15.8), QPointF(20.6, 18.0), QPointF(17.5, 20.2)}));
    } else if (kind == "tk_triangle_down") {
        p.setPen(Qt::NoPen);
        p.setBrush(QColor(185, 185, 185));
        p.drawPolygon(QPolygonF({QPointF(6, 8), QPointF(18, 8), QPointF(12, 15)}));
    } else if (kind.startsWith("tk_")) {
        // The remaining UV Toolkit buttons: compact green/grey line glyphs in the reference's visual language.
        const QString k = kind.mid(3);
        auto arrow = [&](double cx, double cy, double dx, double dy, double len = 5.5) {
            p.setPen(QPen(green, 1.8, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
            p.drawLine(QPointF(cx, cy), QPointF(cx + dx * len, cy + dy * len));
            const double px = -dy, py = dx;
            QPolygonF head;
            head << QPointF(cx + dx * len, cy + dy * len)
                 << QPointF(cx + dx * (len - 3.2) + px * 2.3, cy + dy * (len - 3.2) + py * 2.3)
                 << QPointF(cx + dx * (len - 3.2) - px * 2.3, cy + dy * (len - 3.2) - py * 2.3);
            p.setPen(Qt::NoPen);
            p.setBrush(green);
            p.drawPolygon(head);
        };
        auto check = [&](double x, double y, double w, double h) {
            p.setPen(QPen(green, 1.2));
            p.setBrush(Qt::NoBrush);
            p.drawRect(QRectF(x, y, w, h));
        };
        if (k == "pin_tool") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(light);
            p.drawRect(QRectF(9.0, 4.0, 4.5, 7.5));
            p.drawLine(QPointF(8.0, 4.0), QPointF(14.5, 4.0));
            p.drawLine(QPointF(11.2, 11.5), QPointF(11.2, 17.5));
            p.setPen(QPen(green, 1.5));
            p.drawLine(QPointF(15.0, 15.0), QPointF(19.5, 19.5));
            p.setBrush(QColor(70, 105, 92));
            p.drawEllipse(QPointF(5.0, 17.0), 2.2, 2.2);
        } else if (k == "pin" || k == "invert_pin" || k == "unpin" || k == "unpin_all" || k.contains("pin")) {
            p.setPen(QPen(light, 1.4));
            p.setBrush(light);
            p.drawRect(QRectF(9.5, 5.0, 5.0, 8.5));
            p.drawLine(QPointF(8.5, 5.0), QPointF(15.5, 5.0));
            p.drawLine(QPointF(12.0, 13.5), QPointF(12.0, 19.5));
            if (k == "invert_pin" || k == "unpin" || k == "unpin_all") {
                p.setPen(QPen(green, 1.7));
                p.drawLine(QPointF(4.5, 4.5), QPointF(19.5, 19.5));
            }
            if (k == "unpin_all") {
                p.setPen(QPen(light, 1.2));
                for (int i = 0; i < 3; ++i) p.drawLine(QPointF(4.0, 8.0 + i * 4.0), QPointF(7.0, 8.0 + i * 4.0));
            }
            if (k == "invert_pin") {
                p.setPen(QPen(green, 1.3));
                p.drawLine(QPointF(15.0, 7.0), QPointF(20.0, 7.0));
                p.drawLine(QPointF(17.5, 4.5), QPointF(17.5, 9.5));
            }
        } else if (k == "sel_back" || k == "sel_front") {
            check(4.5, 5.5, 10.0, 12.0);
            p.setPen(QPen(green, 1.4));
            for (int i = 0; i < 2; ++i)
                p.drawLine(QPointF(7.0, 9.0 + i * 3.0), QPointF(12.0, 9.0 + i * 3.0));
            arrow(k == "sel_back" ? 17.5 : 14.0, 12.0, k == "sel_back" ? -1 : 1, 0, 5.0);
        } else if (k == "sel_overlap" || k == "sel_nonoverlap") {
            p.setPen(QPen(green, 1.3));
            p.setBrush(Qt::NoBrush);
            if (k == "sel_overlap") {
                p.setBrush(QColor(95, 173, 136, 90));
                p.drawRect(QRectF(4.5, 4.5, 10.0, 10.0));
                p.drawRect(QRectF(9.5, 9.5, 10.0, 10.0));
            } else {
                p.drawRect(QRectF(3.5, 6.5, 8.0, 8.0));
                p.drawRect(QRectF(12.5, 10.5, 8.0, 8.0));
                p.setPen(QPen(light, 1.0, Qt::DashLine));
                p.drawLine(QPointF(12.5, 6.0), QPointF(12.5, 10.0));
            }
        } else if (k == "sel_border") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(Qt::NoBrush);
            p.drawRect(QRectF(4.5, 4.5, 15.0, 15.0));
            p.setPen(QPen(green, 1.8));
            p.drawRect(QRectF(7.8, 7.8, 8.4, 8.4));
            p.setPen(QPen(light, 1.0, Qt::DotLine));
            p.drawLine(QPointF(4.5, 12), QPointF(20.0, 12));
        } else if (k == "sel_unmapped") {
            p.setPen(QPen(light, 1.3, Qt::DashLine));
            p.setBrush(Qt::NoBrush);
            p.drawRect(QRectF(4.5, 4.5, 15.0, 15.0));
            p.setPen(QPen(green, 1.3, Qt::SolidLine));
            p.drawLine(QPointF(7.0, 17.0), QPointF(17.0, 7.0));
        } else if (k.contains("nudge")) {
            const QString dir = k.startsWith("nudge_") ? k.mid(6) : k;
            p.setPen(QPen(QColor(200, 200, 200), 1.5, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
            if (dir.contains("up") && dir.contains("left")) { p.drawLine(QPointF(8, 8), QPointF(16, 8)); p.drawLine(QPointF(8, 8), QPointF(8, 16)); }
            else if (dir.contains("up") && dir.contains("right")) { p.drawLine(QPointF(8, 8), QPointF(16, 8)); p.drawLine(QPointF(16, 8), QPointF(16, 16)); }
            else if (dir.contains("down") && dir.contains("left")) { p.drawLine(QPointF(8, 8), QPointF(8, 16)); p.drawLine(QPointF(8, 16), QPointF(16, 16)); }
            else if (dir.contains("down") && dir.contains("right")) { p.drawLine(QPointF(16, 8), QPointF(16, 16)); p.drawLine(QPointF(8, 16), QPointF(16, 16)); }
            else if (dir.contains("up")) { p.drawLine(QPointF(7, 16), QPointF(12, 9)); p.drawLine(QPointF(12, 9), QPointF(17, 16)); }
            else if (dir.contains("down")) { p.drawLine(QPointF(7, 8), QPointF(12, 15)); p.drawLine(QPointF(12, 15), QPointF(17, 8)); }
            else if (dir.contains("left")) { p.drawLine(QPointF(15, 7), QPointF(8, 12)); p.drawLine(QPointF(8, 12), QPointF(15, 17)); }
            else if (dir.contains("right")) { p.drawLine(QPointF(9, 7), QPointF(16, 12)); p.drawLine(QPointF(16, 12), QPointF(9, 17)); }
        } else if (k == "snap_center" || k == "snap_corner") {
            p.setPen(QPen(QColor(190, 190, 190), 1.2));
            p.setBrush(QColor(90, 90, 90));
            p.drawRect(QRectF(6.5, 6.5, 11.0, 11.0));
            if (k == "snap_center") {
                p.setPen(Qt::NoPen);
                p.setBrush(QColor(205, 205, 205));
                p.drawEllipse(QPointF(12, 12), 2.0, 2.0);
            } else {
                p.setPen(QPen(green, 1.5));
                p.drawLine(QPointF(6.5, 6.5), QPointF(11.0, 6.5));
                p.drawLine(QPointF(6.5, 6.5), QPointF(6.5, 11.0));
            }
        } else if (k.startsWith("align_")) {
            p.setPen(QPen(light, 1.3));
            p.drawLine(QPointF(4, 19), QPointF(20, 19));
            p.setPen(QPen(green, 1.7));
            if (k == "align_left") { p.drawLine(QPointF(6, 5), QPointF(6, 16)); p.drawLine(QPointF(6, 8), QPointF(16, 8)); p.drawLine(QPointF(6, 13), QPointF(12, 13)); }
            else if (k == "align_right") { p.drawLine(QPointF(18, 5), QPointF(18, 16)); p.drawLine(QPointF(8, 8), QPointF(18, 8)); p.drawLine(QPointF(12, 13), QPointF(18, 13)); }
            else if (k == "align_top") { p.drawLine(QPointF(5, 6), QPointF(16, 6)); p.drawLine(QPointF(8, 6), QPointF(8, 16)); p.drawLine(QPointF(13, 6), QPointF(13, 12)); }
            else if (k == "align_bottom") { p.drawLine(QPointF(5, 18), QPointF(16, 18)); p.drawLine(QPointF(8, 8), QPointF(8, 18)); p.drawLine(QPointF(13, 12), QPointF(13, 18)); }
            else if (k == "align_mid_u") { p.drawLine(QPointF(12, 5), QPointF(12, 16)); p.drawLine(QPointF(7, 8), QPointF(17, 8)); p.drawLine(QPointF(5, 13), QPointF(19, 13)); }
            else { p.drawLine(QPointF(5, 12), QPointF(16, 12)); p.drawLine(QPointF(8, 7), QPointF(8, 17)); p.drawLine(QPointF(13, 5), QPointF(13, 19)); }
        } else if (k == "create_auto") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(4.0, 6.0, 10.0, 10.0));
            p.setBrush(green.darker(130));
            p.drawRect(QRectF(10.0, 4.0, 10.0, 10.0));
            p.setPen(QPen(green, 1.4));
            p.drawLine(QPointF(6, 15), QPointF(17, 5));
        } else if (k == "create_normal") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(QColor(70, 105, 92));
            p.drawPolygon(QPolygonF({QPointF(4, 17), QPointF(15, 17), QPointF(20, 11), QPointF(9, 11)}));
            p.setPen(QPen(green, 1.6));
            p.drawLine(QPointF(12, 11), QPointF(12, 4));
            p.drawPolygon(QPolygonF({QPointF(12, 3), QPointF(9, 7), QPointF(15, 7)}));
        } else if (k == "create_cyl") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(6, 7, 12, 10));
            p.drawEllipse(QRectF(6, 4, 12, 5));
            p.setPen(QPen(green, 1.1));
            p.drawArc(QRectF(6, 15, 12, 5), 180 * 16, 180 * 16);
            p.drawLine(QPointF(12, 4), QPointF(12, 19));
        } else if (k == "create_planar") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(QColor(70, 105, 92));
            p.drawPolygon(QPolygonF({QPointF(4, 15), QPointF(8, 6), QPointF(20, 9), QPointF(16, 18)}));
            p.setPen(QPen(green, 1.1));
            p.drawLine(QPointF(8, 6), QPointF(16, 18));
            p.drawLine(QPointF(6, 11), QPointF(18, 14));
        } else if (k == "create_sphere") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(QColor(70, 105, 92));
            p.drawEllipse(QPointF(12, 12), 8, 8);
            p.setPen(QPen(green, 1.1));
            p.drawEllipse(QPointF(12, 12), 3.5, 8);
            p.drawLine(QPointF(4, 12), QPointF(20, 12));
        } else if (k == "create_best") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(QColor(70, 105, 92));
            p.drawPolygon(QPolygonF({QPointF(4, 16), QPointF(9, 5), QPointF(20, 10), QPointF(14, 19)}));
            p.setPen(QPen(green, 1.5));
            p.drawLine(QPointF(8, 14), QPointF(16, 9));
            p.drawLine(QPointF(12, 8), QPointF(16, 9));
            p.drawLine(QPointF(15, 13), QPointF(16, 9));
        } else if (k == "create_cam") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(4, 9, 11, 8));
            p.drawPolygon(QPolygonF({QPointF(15, 12), QPointF(21, 8), QPointF(21, 18), QPointF(15, 14)}));
            p.setPen(QPen(green, 1.2));
            p.drawEllipse(QPointF(9, 13), 2.5, 2.5);
        } else if (k == "create_contour") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(Qt::NoBrush);
            for (int i = 0; i < 3; ++i) {
                QPainterPath path;
                path.moveTo(4, 7 + i * 5);
                path.cubicTo(9, 3 + i * 5, 15, 11 + i * 5, 20, 7 + i * 5);
                p.setPen(QPen(i == 1 ? green : light, 1.3));
                p.drawPath(path);
            }
        } else if (k == "cut_autoseam") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(4, 4, 16, 16));
            p.setPen(QPen(green, 1.6, Qt::DashLine));
            p.drawLine(QPointF(4, 4), QPointF(20, 20));
            p.setPen(QPen(light, 1.1));
            p.drawLine(QPointF(20, 4), QPointF(4, 20));
        } else if (k == "cut_cut") {
            p.setPen(QPen(light, 1.4));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(4, 4, 16, 16));
            p.setPen(QPen(green, 1.7));
            p.drawLine(QPointF(4, 12), QPointF(20, 12));
            p.drawLine(QPointF(12, 9), QPointF(12, 15));
        } else if (k == "cut_tool") {
            p.setPen(QPen(light, 1.4));
            p.drawLine(QPointF(4, 18), QPointF(18, 4));
            p.setPen(QPen(green, 1.6));
            p.drawLine(QPointF(15, 4), QPointF(20, 9));
            p.drawArc(QRectF(4, 5, 7, 7), 0, 180 * 16);
            p.drawArc(QRectF(7, 5, 7, 7), 0, 180 * 16);
        } else if (k == "cut_create") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(QColor(70, 105, 92));
            p.drawPolygon(QPolygonF({QPointF(5, 8), QPointF(12, 4), QPointF(19, 8), QPointF(16, 18), QPointF(8, 18)}));
            p.setPen(QPen(green, 1.8));
            p.drawLine(QPointF(12, 9), QPointF(12, 16));
            p.drawLine(QPointF(8.5, 12.5), QPointF(15.5, 12.5));
        } else if (k == "cut_grid") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(Qt::NoBrush);
            p.drawRect(QRectF(4, 4, 16, 16));
            p.setPen(QPen(green, 1.2));
            p.drawLine(QPointF(12, 4), QPointF(12, 20));
            p.drawLine(QPointF(4, 12), QPointF(20, 12));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(6, 6, 4, 4));
            p.drawRect(QRectF(14, 14, 4, 4));
        } else if (k == "cut_sew" || k == "cut_sew_tool" || k == "cut_stitch") {
            p.setPen(QPen(light, 1.4));
            p.setBrush(Qt::NoBrush);
            if (k == "cut_stitch") {
                p.drawLine(QPointF(4, 18), QPointF(20, 6));
                p.setPen(QPen(green, 1.5, Qt::DashLine));
                for (int i = 0; i < 4; ++i) p.drawLine(QPointF(7 + i * 3, 9 + i * 2), QPointF(9 + i * 3, 14 + i * 2));
                p.setPen(QPen(green, 1.4));
                p.drawLine(QPointF(12, 4), QPointF(12, 20));
            } else {
                p.drawLine(QPointF(5, 6), QPointF(15, 17));
                p.setPen(QPen(green, 1.5));
                p.drawEllipse(QPointF(17.5, 6.5), 2.0, 2.0);
                for (int i = 0; i < 3; ++i) p.drawLine(QPointF(7 + i * 3, 13 + i * 2), QPointF(9 + i * 3, 11 + i * 2));
                if (k == "cut_sew_tool") {
                    p.setPen(QPen(light, 1.2));
                    p.drawEllipse(QPointF(5.5, 18.5), 2.5, 2.5);
                }
            }
        } else if (k == "unfold") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(QColor(70, 105, 92));
            QPolygonF diamond;
            diamond << QPointF(12, 4) << QPointF(20, 12) << QPointF(12, 20) << QPointF(4, 12);
            p.drawPolygon(diamond);
            p.setPen(QPen(green, 1.5));
            p.drawLine(QPointF(8, 12), QPointF(16, 12));
            p.drawLine(QPointF(12, 8), QPointF(12, 16));
        } else if (k == "unfold_along") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(QColor(70, 105, 92));
            QPolygonF diamond;
            diamond << QPointF(12, 5) << QPointF(19, 12) << QPointF(12, 19) << QPointF(5, 12);
            p.drawPolygon(diamond);
            p.setPen(QPen(green, 1.7));
            arrow(4, 12, 1, 0, 7);
            arrow(20, 12, -1, 0, 7);
        } else if (k == "unfold_tool") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(Qt::NoBrush);
            p.drawPolygon(QPolygonF({QPointF(12, 3), QPointF(20, 11), QPointF(12, 18), QPointF(4, 11)}));
            p.setPen(QPen(green, 1.5));
            p.drawEllipse(QPointF(15, 16), 4.0, 4.0);
            p.drawLine(QPointF(11, 5), QPointF(5, 11));
        } else if (k == "opt" || k == "opt_tool") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(QColor(70, 105, 92));
            p.drawRoundedRect(QRectF(4, 5, 16, 14), 3, 3);
            p.setPen(QPen(green, 1.6));
            QPainterPath path;
            path.moveTo(6, 15);
            path.cubicTo(10, 6, 14, 17, 18, 9);
            p.drawPath(path);
            if (k == "opt_tool") {
                p.setBrush(green);
                p.setPen(Qt::NoPen);
                p.drawEllipse(QPointF(18, 17), 2.2, 2.2);
            }
        } else if (k == "straighten_border") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(Qt::NoBrush);
            p.drawRect(QRectF(4, 4, 16, 16));
            p.setPen(QPen(green, 1.8));
            p.drawLine(QPointF(4, 20), QPointF(20, 4));
        } else if (k == "straighten_shell") {
            p.setPen(QPen(green, 1.6));
            p.setBrush(QColor(70, 105, 92));
            p.drawPolygon(QPolygonF({QPointF(5, 8), QPointF(17, 4), QPointF(19, 16), QPointF(8, 19)}));
            p.setPen(QPen(light, 1.4));
            p.setBrush(Qt::NoBrush);
            p.drawRect(QRectF(6, 6, 12, 12));
        } else if (k == "straighten_uv") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(Qt::NoBrush);
            for (int i = 0; i < 3; ++i) p.drawLine(QPointF(4, 7 + i * 5), QPointF(20, 7 + i * 5));
            p.setPen(QPen(green, 1.5));
            p.drawLine(QPointF(6, 5), QPointF(18, 19));
        } else if (k == "rectangle") {
            p.setPen(QPen(green, 1.5));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(4, 5, 16, 14));
            p.setPen(QPen(light, 1.0));
            p.drawLine(QPointF(4, 12), QPointF(20, 12));
            p.drawLine(QPointF(12, 5), QPointF(12, 19));
        } else if (k == "grab") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(QColor(70, 105, 92));
            p.drawPolygon(QPolygonF({QPointF(8, 20), QPointF(6, 13), QPointF(8, 12), QPointF(10, 15), QPointF(10, 8), QPointF(12, 8), QPointF(12, 13), QPointF(13, 13), QPointF(13, 9), QPointF(15, 9), QPointF(15, 14), QPointF(16, 14), QPointF(16, 11), QPointF(18, 11), QPointF(18, 19)}));
            p.setPen(QPen(green, 1.3));
            arrow(4, 6, 1, 0, 3);
        } else if (k == "lattice") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(Qt::NoBrush);
            for (int i = 0; i < 3; ++i) {
                p.drawLine(QPointF(5 + i * 7, 4), QPointF(5 + i * 7, 20));
                p.drawLine(QPointF(4, 5 + i * 7), QPointF(20, 5 + i * 7));
            }
            p.setBrush(green);
            p.setPen(Qt::NoPen);
            for (int i = 0; i < 3; ++i)
                for (int j = 0; j < 3; ++j)
                    p.drawEllipse(QPointF(5 + i * 7, 5 + j * 7), 2.0, 2.0);
        } else if (k == "pinch") {
            p.setPen(QPen(green, 1.7));
            arrow(4, 12, 1, 0, 5);
            arrow(20, 12, -1, 0, 5);
            arrow(12, 4, 0, 1, 5);
            arrow(12, 20, 0, -1, 5);
            p.setPen(QPen(light, 1.2));
            p.setBrush(Qt::NoBrush);
            p.drawEllipse(QPointF(12, 12), 1.5, 1.5);
        } else if (k == "smear") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(QColor(70, 105, 92));
            p.drawEllipse(QPointF(8, 12), 4, 6);
            p.setPen(QPen(green, 1.8));
            QPainterPath path;
            path.moveTo(10, 12);
            path.cubicTo(14, 6, 18, 18, 21, 12);
            p.drawPath(path);
            arrow(21, 12, 1, 0, 2);
        } else if (k == "orient") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(7, 7, 10, 10));
            p.setPen(QPen(green, 1.4));
            arrow(12, 12, 0, -1, 8);
            arrow(12, 12, 1, 0, 8);
        } else if (k == "orient_edge") {
            p.setPen(QPen(light, 1.4));
            p.drawLine(QPointF(4, 18), QPointF(20, 8));
            p.setPen(QPen(green, 1.6));
            arrow(12, 13, 1, 0, 7);
        } else if (k == "stack") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(4, 10, 10, 10));
            p.setBrush(green);
            p.drawRect(QRectF(9, 5, 10, 10));
            p.setBrush(Qt::NoBrush);
            p.drawRect(QRectF(7, 8, 10, 10));
        } else if (k == "unstack") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(3, 4, 8, 8));
            p.setBrush(green);
            p.drawRect(QRectF(12, 11, 8, 8));
            p.setPen(QPen(light, 1.0, Qt::DashLine));
            p.drawLine(QPointF(11, 6), QPointF(14, 9));
        } else if (k == "stack_orient") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(3, 11, 9, 9));
            p.setBrush(green);
            p.drawRect(QRectF(8, 5, 9, 9));
            p.setPen(QPen(light, 1.5));
            p.setBrush(Qt::NoBrush);
            p.drawArc(QRectF(14, 3, 7, 7), 30 * 16, 250 * 16);
        } else if (k == "stack_similar") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(4, 10, 9, 9));
            p.setBrush(green);
            p.drawRect(QRectF(10, 5, 9, 9));
            p.setPen(QPen(light, 1.2));
            p.drawLine(QPointF(8, 14), QPointF(14, 9));
        } else if (k == "gather") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(8, 8, 8, 8));
            p.setPen(QPen(green, 1.5));
            arrow(2, 5, 1, 1, 5);
            arrow(22, 5, -1, 1, 5);
            arrow(2, 19, 1, -1, 5);
            arrow(22, 19, -1, -1, 5);
        } else if (k == "randomize") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(Qt::NoBrush);
            p.drawRoundedRect(QRectF(4, 4, 16, 16), 2, 2);
            p.setBrush(green);
            p.setPen(Qt::NoPen);
            for (auto [x, y] : {QPointF(8, 8), QPointF(12, 12), QPointF(16, 8), QPointF(8, 16), QPointF(16, 16)})
                p.drawEllipse(x, y, 1.8, 1.8);
        } else if (k == "layout") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(4, 4, 6, 8));
            p.drawRect(QRectF(12, 4, 8, 5));
            p.setBrush(green);
            p.drawRect(QRectF(4, 14, 8, 6));
            p.drawRect(QRectF(14, 11, 6, 9));
        } else if (k == "layout_along") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(3, 7, 6, 10));
            p.drawRect(QRectF(10, 7, 4, 10));
            p.setBrush(green);
            p.drawRect(QRectF(15, 7, 6, 10));
            p.setPen(QPen(green, 1.3));
            p.drawLine(QPointF(2, 20), QPointF(22, 20));
        } else if (k == "snap_together") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(3, 5, 7, 12));
            p.setBrush(green);
            p.drawRect(QRectF(14, 5, 7, 12));
            p.setPen(QPen(light, 1.4));
            p.drawLine(QPointF(10, 12), QPointF(14, 12));
            p.setBrush(light);
            p.drawEllipse(QPointF(12, 12), 1.7, 1.7);
        } else if (k == "snap_stack") {
            p.setPen(QPen(light, 1.2));
            p.setBrush(QColor(70, 105, 92));
            p.drawRect(QRectF(5, 12, 14, 6));
            p.setBrush(green);
            p.drawRect(QRectF(8, 6, 8, 6));
            p.setPen(QPen(light, 1.4));
            arrow(12, 5, 0, -1, 4);
        } else if (k == "match_grid") {
            check(4.5, 4.5, 15, 15);
            p.setPen(QPen(green, 1.1));
            p.drawLine(QPointF(9.5, 4.5), QPointF(9.5, 19.5));
            p.drawLine(QPointF(14.5, 4.5), QPointF(14.5, 19.5));
            p.drawLine(QPointF(4.5, 9.5), QPointF(19.5, 9.5));
            p.drawLine(QPointF(4.5, 14.5), QPointF(19.5, 14.5));
        } else if (k == "match_uvs") {
            p.setPen(QPen(light, 1.3));
            p.setBrush(Qt::NoBrush);
            p.drawEllipse(QPointF(7, 10), 3.0, 3.0);
            p.drawEllipse(QPointF(16, 14), 3.0, 3.0);
            p.setPen(QPen(green, 1.5));
            p.drawLine(QPointF(9, 11), QPointF(14, 13));
            arrow(12, 12, 1, 1, 3);
        } else if (k == "normalize") {
            check(5.5, 5.5, 13, 13);
            p.setPen(QPen(green, 1.3));
            p.drawLine(QPointF(5.5, 5.5), QPointF(18.5, 18.5));
            p.drawLine(QPointF(18.5, 5.5), QPointF(5.5, 18.5));
        } else if (k == "linear_align") {
            p.setPen(QPen(green, 1.6));
            p.drawLine(QPointF(4, 19), QPointF(20, 5));
            p.setPen(QPen(light, 1.3));
            p.setBrush(light);
            p.drawEllipse(QPointF(8, 15), 1.5, 1.5);
            p.drawEllipse(QPointF(12, 11), 1.5, 1.5);
            p.drawEllipse(QPointF(17, 7), 1.5, 1.5);
        } else if (k == "measure") {
            p.setPen(QPen(light, 1.4));
            p.drawLine(QPointF(4, 16), QPointF(20, 16));
            for (int i = 0; i < 5; ++i) p.drawLine(QPointF(5 + i * 3.5, 16), QPointF(5 + i * 3.5, 12));
        } else if (k == "rotate_ccw" || k == "rotate_cw") {
            p.setPen(QPen(green, 1.8));
            p.setBrush(Qt::NoBrush);
            p.drawArc(QRectF(5, 5, 14, 14), (k == "rotate_ccw" ? 30 : 150) * 16, 240 * 16);
            p.setBrush(green);
            p.setPen(Qt::NoPen);
            if (k == "rotate_ccw") p.drawPolygon(QPolygonF({QPointF(5, 8), QPointF(10, 8), QPointF(7, 12)}));
            else p.drawPolygon(QPolygonF({QPointF(19, 8), QPointF(14, 8), QPointF(17, 12)}));
        } else if (k == "flip") {
            p.setPen(QPen(light, 1.4));
            p.setBrush(Qt::NoBrush);
            p.drawLine(QPointF(12, 4), QPointF(12, 20));
            p.setBrush(QColor(110, 110, 110));
            p.drawPolygon(QPolygonF({QPointF(10, 6), QPointF(4, 18), QPointF(10, 18)}));
            p.setBrush(green);
            p.drawPolygon(QPolygonF({QPointF(14, 6), QPointF(20, 18), QPointF(14, 18)}));
        } else if (k == "distribute") {
            p.setPen(QPen(green, 1.4));
            for (int i = 0; i < 3; ++i) p.drawLine(QPointF(5 + i * 6, 7), QPointF(5 + i * 6, 17));
            p.setPen(QPen(light, 1.2));
            p.drawLine(QPointF(4, 12), QPointF(20, 12));
        } else if (k == "scale") {
            p.setPen(QPen(green, 1.6));
            p.setBrush(Qt::NoBrush);
            p.drawRect(QRectF(7, 7, 10, 10));
            p.drawLine(QPointF(12, 4), QPointF(12, 7));
            p.drawLine(QPointF(12, 17), QPointF(12, 20));
            p.drawLine(QPointF(4, 12), QPointF(7, 12));
            p.drawLine(QPointF(17, 12), QPointF(20, 12));
        } else {
            // Generic toolkit glyph: a small framed checker block with a green accent.
            p.setPen(QPen(light, 1.2));
            p.setBrush(Qt::NoBrush);
            p.drawRect(QRectF(4.5, 4.5, 15, 15));
            p.setPen(Qt::NoPen);
            p.setBrush(green);
            p.drawRect(QRectF(8, 8, 8, 8));
        }
    } else {
        // A small neutral placeholder for the few menu-only glyphs.
        p.setPen(QPen(grey, 1.4));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(5, 5, 14, 14));
    }
    p.end();
    return pm;
}

QIcon uv_icon(const QString& kind, int size, bool dim) {
    return themed_icon([kind, size, dim](const QSize& requested) {
        const int side = qMax(1, qMin(requested.width(), requested.height()));
        QPixmap pm = uv_icon_pixmap(kind, side > 0 ? side : size, dim);
        return pm;
    });
}

} // namespace az
