#include "icons.h"

#include <QGuiApplication>
#include <QHash>
#include <QIconEngine>
#include <QImage>
#include <QPalette>
#include <QPainter>
#include <QPainterPath>
#include <QPixmap>
#include <algorithm>
#include <cmath>

namespace az {

bool draw_sculpt_icon(QPainter& p, const QString& tool);


bool draw_more(const QString& name, QPainter& p);
bool draw_render_icon(const QString& name, QPainter& p);
bool draw_shelf_icon(const QString& name, QPainter& p);

namespace {

const QColor kInk(215, 215, 215);
const QColor kBlue(95, 160, 220);
const QColor kOrange(240, 160, 50);
const QColor kGreen(110, 200, 120);
const QColor kRed(220, 90, 80);
const QColor kFill(150, 170, 190);
const QColor kSePaper(206, 206, 206);
const QColor kSeTeal(72, 176, 190);
const QColor kSeDark(38, 38, 38);

// A cube in a simple oblique view, on a 32 unit canvas.
void cube(QPainter& p, QRectF r, const QColor& c, bool fill = true) {
    double s = r.width(), x = r.left(), y = r.top();
    QPointF a(x + s * 0.2, y + s * 0.38), b(x + s * 0.62, y + s * 0.38), cc(x + s * 0.62, y + s * 0.85), d(x + s * 0.2, y + s * 0.85);
    QPointF o(s * 0.18, -s * 0.2);
    if (fill) {
        p.setBrush(c.darker(160));
        p.drawPolygon(QPolygonF({a, b, cc, d}));
        p.setBrush(c.darker(120));
        p.drawPolygon(QPolygonF({a, a + o, b + o, b}));
        p.setBrush(c.darker(200));
        p.drawPolygon(QPolygonF({b, b + o, cc + o, cc}));
    } else {
        p.setBrush(Qt::NoBrush);
        p.drawPolygon(QPolygonF({a, b, cc, d}));
        p.drawPolyline(QPolygonF({a, a + o, b + o, b}));
        p.drawPolyline(QPolygonF({b + o, cc + o, cc}));
    }
}

void arrow(QPainter& p, QPointF from, QPointF to, double head) {
    p.drawLine(from, to);
    QPointF d = to - from;
    double l = std::hypot(d.x(), d.y());
    if (l < 1e-6) return;
    QPointF u = d / l, n(-u.y(), u.x());
    QPolygonF h({to, to - u * head + n * head * 0.5, to - u * head - n * head * 0.5});
    p.setBrush(p.pen().color());
    p.drawPolygon(h);
}

QPixmap draw(const QString& name, int size) {
    QPixmap pm(size, size);
    pm.fill(Qt::transparent);
    QPainter p(&pm);
    p.setRenderHint(QPainter::Antialiasing);
    p.scale(size / 32.0, size / 32.0);
    QPen pen(kInk, 1.6, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin);
    p.setPen(pen);
    QRectF full(0, 0, 32, 32);
    auto pen_color = [&](const QColor& c, double w = 1.6) { p.setPen(QPen(c, w, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin)); };

    // brushSculpt, brushSmooth and the rest: the sculpting tools.
    if (name.startsWith("brush") && name.size() > 5 && draw_sculpt_icon(p, name.mid(5).toLower())) return pm;

    if (name == "select") {
        QPolygonF a({{9, 4}, {9, 25}, {14, 20}, {18, 28}, {21, 27}, {17, 19}, {24, 19}});
        p.setBrush(kInk);
        p.setPen(QPen(QColor(40, 40, 40), 1.2));
        p.drawPolygon(a);
    } else if (name == "lasso") {
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QRectF(5, 6, 22, 14));
        p.drawLine(QPointF(10, 19), QPointF(8, 27));
    } else if (name == "move") {
        pen_color(kRed);
        arrow(p, {16, 16}, {29, 16}, 6);
        pen_color(kGreen);
        arrow(p, {16, 16}, {16, 3}, 6);
        pen_color(kBlue);
        arrow(p, {16, 16}, {6, 26}, 6);
    } else if (name == "rotate") {
        p.setBrush(Qt::NoBrush);
        pen_color(kRed);
        p.drawEllipse(QRectF(5, 12, 22, 8));
        pen_color(kGreen);
        p.drawEllipse(QRectF(12, 5, 8, 22));
        pen_color(kBlue);
        p.drawEllipse(QRectF(5, 5, 22, 22));
    } else if (name == "scale") {
        pen_color(kRed);
        p.drawLine(QPointF(16, 16), QPointF(27, 16));
        p.setBrush(kRed);
        p.drawRect(QRectF(25, 14, 5, 5));
        pen_color(kGreen);
        p.drawLine(QPointF(16, 16), QPointF(16, 5));
        p.setBrush(kGreen);
        p.drawRect(QRectF(14, 2, 5, 5));
        pen_color(kBlue);
        p.drawLine(QPointF(16, 16), QPointF(7, 25));
        p.setBrush(kBlue);
        p.drawRect(QRectF(4, 23, 5, 5));
        p.setBrush(kOrange);
        pen_color(kOrange);
        p.drawRect(QRectF(13.5, 13.5, 5, 5));
    } else if (name == "lastTool") {
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(6, 6, 20, 20));
        p.drawText(full, Qt::AlignCenter, "T");
    } else if (name == "cube" || name == "mesh") {
        pen_color(kInk, 1.0);
        cube(p, QRectF(2, 2, 28, 28), kFill);
    } else if (name == "sphere") {
        QRadialGradient g(QPointF(12, 11), 16);
        g.setColorAt(0, kFill.lighter(130));
        g.setColorAt(1, kFill.darker(220));
        p.setBrush(g);
        p.setPen(Qt::NoPen);
        p.drawEllipse(QRectF(4, 4, 24, 24));
    } else if (name == "cylinder") {
        p.setBrush(kFill.darker(170));
        p.setPen(Qt::NoPen);
        p.drawRect(QRectF(7, 8, 18, 17));
        p.drawEllipse(QRectF(7, 21, 18, 7));
        p.setBrush(kFill.darker(110));
        p.drawEllipse(QRectF(7, 4, 18, 7));
    } else if (name == "cone") {
        p.setBrush(kFill.darker(160));
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({{16, 3}, {26, 25}, {6, 25}}));
        p.drawEllipse(QRectF(6, 21, 20, 7));
    } else if (name == "plane") {
        p.setBrush(kFill.darker(140));
        pen_color(kInk, 1.0);
        QPolygonF q({{3, 20}, {17, 12}, {29, 16}, {15, 25}});
        p.drawPolygon(q);
        p.drawLine(QPointF(10, 16), QPointF(22, 20.5));
        p.drawLine(QPointF(9, 22.5), QPointF(23, 14));
    } else if (name == "torus") {
        p.setBrush(kFill.darker(150));
        p.setPen(Qt::NoPen);
        QPainterPath path;
        path.addEllipse(QRectF(3, 8, 26, 16));
        path.addEllipse(QRectF(11, 13, 10, 6));
        path.setFillRule(Qt::OddEvenFill);
        p.drawPath(path);
    } else if (name == "disc") {
        p.setBrush(kFill.darker(140));
        p.setPen(Qt::NoPen);
        p.drawEllipse(QRectF(3, 10, 26, 13));
    } else if (name == "pipe") {
        p.setBrush(kFill.darker(170));
        p.setPen(Qt::NoPen);
        p.drawRect(QRectF(6, 8, 20, 16));
        p.drawEllipse(QRectF(6, 20, 20, 8));
        p.setBrush(kFill.darker(110));
        p.drawEllipse(QRectF(6, 4, 20, 8));
        p.setBrush(QColor(40, 40, 40));
        p.drawEllipse(QRectF(11, 5.5, 10, 5));
    } else if (name == "home") {
        p.setPen(Qt::NoPen);
        p.setBrush(QColor(230, 230, 230));
        p.drawPolygon(QPolygonF({{16, 4}, {29, 15}, {25, 15}, {25, 28}, {7, 28}, {7, 15}, {3, 15}}));
        p.setBrush(QColor(210, 120, 60));
        p.drawRect(QRectF(13, 19, 6, 9));
    } else if (name == "new") {
        p.setBrush(QColor(230, 230, 230));
        p.drawPolygon(QPolygonF({{7, 3}, {20, 3}, {25, 8}, {25, 29}, {7, 29}}));
    } else if (name == "open") {
        p.setBrush(QColor(210, 170, 80));
        p.setPen(Qt::NoPen);
        p.drawRect(QRectF(3, 9, 26, 18));
        p.drawRect(QRectF(3, 6, 10, 4));
        p.setBrush(QColor(240, 200, 110));
        p.drawPolygon(QPolygonF({{7, 14}, {31, 14}, {27, 27}, {3, 27}}));
    } else if (name == "save") {
        p.setBrush(kBlue.darker(130));
        p.setPen(Qt::NoPen);
        p.drawRect(QRectF(4, 4, 24, 24));
        p.setBrush(QColor(230, 230, 230));
        p.drawRect(QRectF(9, 4, 14, 8));
        p.drawRect(QRectF(8, 17, 16, 11));
    } else if (name == "undo" || name == "redo") {
        p.setBrush(Qt::NoBrush);
        if (name == "redo") {
            p.translate(32, 0);
            p.scale(-1, 1);
        }
        QPainterPath path;
        path.moveTo(9, 13);
        path.cubicTo(18, 6, 29, 10, 26, 24);
        p.drawPath(path);
        p.setBrush(kInk);
        p.drawPolygon(QPolygonF({{4, 13}, {12, 8}, {12, 18}}));
    } else if (name == "object") {
        pen_color(kInk, 1.0);
        cube(p, QRectF(2, 2, 28, 28), kFill);
    } else if (name == "vertex" || name == "edge" || name == "face" || name == "uv") {
        pen_color(QColor(170, 170, 200), 1.0);
        cube(p, QRectF(2, 2, 28, 28), kFill, name == "face");
        if (name == "vertex") {
            p.setBrush(QColor(200, 80, 200));
            p.setPen(Qt::NoPen);
            for (QPointF c : {QPointF(7.6, 12.6), QPointF(19.4, 12.6), QPointF(19.4, 25.8), QPointF(7.6, 25.8), QPointF(12.6, 7), QPointF(24.4, 7), QPointF(24.4, 20.2)})
                p.drawEllipse(c, 2.4, 2.4);
        } else if (name == "edge") {
            pen_color(kOrange, 2.4);
            p.drawLine(QPointF(19.4, 12.6), QPointF(19.4, 25.8));
        } else if (name == "uv") {
            pen_color(kGreen, 1.0);
            p.drawText(full, Qt::AlignCenter, "UV");
        }
    } else if (name == "uvShellSel") {
        // UV shells: two islands, the way the UV Toolkit's button shows them.
        pen_color(kGreen, 1.4);
        p.setBrush(QColor(80, 160, 90, 90));
        p.drawRect(QRectF(4, 4, 11, 24));
        p.drawRect(QRectF(18, 10, 10, 12));
    } else if (name == "history") {
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QRectF(5, 5, 22, 22));
        p.drawLine(QPointF(16, 16), QPointF(16, 9));
        p.drawLine(QPointF(16, 16), QPointF(21, 19));
    } else if (name == "single" || name == "four" || name == "perspOutliner") {
        p.setBrush(Qt::NoBrush);
        pen_color(kInk, 1.4);
        p.drawRect(QRectF(4, 6, 24, 20));
        if (name == "four") {
            p.drawLine(QPointF(16, 6), QPointF(16, 26));
            p.drawLine(QPointF(4, 16), QPointF(28, 16));
        } else if (name == "perspOutliner") {
            p.drawLine(QPointF(11, 6), QPointF(11, 26));
        }
    } else if (name == "transform") {
        // An empty transform: its three axes, heavy enough to read at the Outliner's size.
        pen_color(QColor(240, 90, 90), 3.2);
        p.drawLine(QPointF(15, 18), QPointF(28, 18));
        pen_color(QColor(110, 220, 110), 3.2);
        p.drawLine(QPointF(15, 18), QPointF(15, 4));
        pen_color(QColor(110, 160, 255), 3.2);
        p.drawLine(QPointF(15, 18), QPointF(5, 28));
    } else if (name == "group") {
        p.setBrush(QColor(200, 200, 200));
        p.setPen(Qt::NoPen);
        p.drawRect(QRectF(5, 5, 9, 9));
        p.drawRect(QRectF(18, 5, 9, 9));
        p.drawRect(QRectF(5, 18, 9, 9));
        p.drawRect(QRectF(18, 18, 9, 9));
    } else if (name == "locator") {
        pen_color(QColor(235, 235, 235), 2.4);
        p.drawLine(QPointF(16, 3), QPointF(16, 29));
        p.drawLine(QPointF(3, 16), QPointF(29, 16));
        p.drawLine(QPointF(8, 24), QPointF(24, 8));
    } else if (name == "pointLight" || name == "ambientLight" || name == "lightsAll") {
        const QColor sun(240, 215, 110);
        pen_color(sun, 1.6);
        p.setBrush(name == "ambientLight" ? Qt::NoBrush : QBrush(sun));
        p.drawEllipse(QPointF(16, 16), 6, 6);
        for (int i = 0; i < 8; ++i) {
            const double a = i * 3.14159265 / 4;
            p.drawLine(QPointF(16 + 9 * std::cos(a), 16 + 9 * std::sin(a)), QPointF(16 + 13 * std::cos(a), 16 + 13 * std::sin(a)));
        }
    } else if (name == "directionalLight") {
        pen_color(QColor(240, 215, 110), 1.6);
        for (int x : {8, 16, 24}) {
            p.drawLine(QPointF(x, 5), QPointF(x, 26));
            p.drawLine(QPointF(x, 26), QPointF(x - 3, 20));
            p.drawLine(QPointF(x, 26), QPointF(x + 3, 20));
        }
    } else if (name == "spotLight") {
        pen_color(QColor(240, 215, 110), 1.6);
        p.drawLine(QPointF(16, 4), QPointF(5, 25));
        p.drawLine(QPointF(16, 4), QPointF(27, 25));
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QRectF(5, 21, 22, 7));
    } else if (name == "areaLight") {
        pen_color(QColor(240, 215, 110), 1.6);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(6, 6, 20, 14));
        p.drawLine(QPointF(16, 20), QPointF(16, 29));
    } else if (name == "volumeLight") {
        pen_color(QColor(240, 215, 110), 1.6);
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QPointF(16, 16), 12, 12);
        p.drawEllipse(QRectF(4, 12, 24, 8));
    } else if (name == "camera") {
        p.setBrush(QColor(170, 170, 170));
        p.setPen(Qt::NoPen);
        p.drawRect(QRectF(4, 10, 17, 13));
        p.drawPolygon(QPolygonF({{21, 14}, {28, 10}, {28, 23}, {21, 19}}));
    } else if (name == "dgNode") {
        // A node that isn't in the DAG: a box with its two plugs.
        p.setBrush(Qt::NoBrush);
        p.drawRoundedRect(QRectF(8, 8, 16, 16), 3, 3);
        p.drawLine(QPointF(3, 16), QPointF(8, 16));
        p.drawLine(QPointF(24, 16), QPointF(29, 16));
    } else if (name == "set" || name == "objectSet") {
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QRectF(4, 8, 14, 14));
        p.drawEllipse(QRectF(14, 8, 14, 14));
    } else if (name == "character") {
        // An orange figure gathered into a set: our own drawing in the reference's orange character-set visual language.
        p.setPen(QPen(kOrange.darker(150), 1.4, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.setBrush(kOrange);
        p.drawEllipse(QRectF(11, 4, 10, 10));
        QPainterPath body;
        body.moveTo(6, 27);
        body.cubicTo(6, 18, 11, 15, 16, 15);
        body.cubicTo(21, 15, 26, 18, 26, 27);
        body.closeSubpath();
        p.setBrush(kOrange.darker(112));
        p.drawPath(body);
        p.setBrush(Qt::NoBrush);
        p.setPen(QPen(kOrange, 1.6, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.drawArc(QRectF(2.5, 19, 8, 8), 40 * 16, 240 * 16);
        p.drawArc(QRectF(21.5, 19, 8, 8), 260 * 16, 240 * 16);
    } else if (name == "layer") {
        p.setBrush(kBlue.darker(120));
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({{16, 6}, {28, 12}, {16, 18}, {4, 12}}));
        p.setBrush(kBlue.darker(170));
        p.drawPolygon(QPolygonF({{4, 17}, {16, 23}, {28, 17}, {28, 20}, {16, 26}, {4, 20}}));
    } else if (name == "extrude") {
        pen_color(kInk, 1.0);
        cube(p, QRectF(2, 8, 24, 24), kFill);
        pen_color(kOrange, 1.8);
        arrow(p, {18, 12}, {18, 2}, 5);
    } else if (name == "bevel") {
        p.setBrush(kFill.darker(150));
        p.setPen(QPen(kInk, 1.0));
        p.drawPolygon(QPolygonF({{4, 28}, {4, 12}, {12, 4}, {28, 4}, {28, 28}}));
        pen_color(kOrange, 2.0);
        p.drawLine(QPointF(4, 12), QPointF(12, 4));
    } else if (name == "bridge") {
        p.setBrush(kFill.darker(150));
        p.setPen(Qt::NoPen);
        p.drawRect(QRectF(2, 10, 8, 14));
        p.drawRect(QRectF(22, 10, 8, 14));
        p.setBrush(kOrange.darker(130));
        p.drawRect(QRectF(10, 13, 12, 8));
    } else if (name == "insertLoop" || name == "offsetLoop") {
        p.setBrush(kFill.darker(160));
        p.setPen(QPen(kInk, 1.0));
        p.drawRect(QRectF(4, 6, 24, 20));
        pen_color(kOrange, 1.8);
        p.drawLine(QPointF(16, 6), QPointF(16, 26));
        if (name == "offsetLoop") {
            p.drawLine(QPointF(10, 6), QPointF(10, 26));
            p.drawLine(QPointF(22, 6), QPointF(22, 26));
        }
    } else if (name == "merge" || name == "collapse") {
        p.setBrush(kOrange);
        p.setPen(Qt::NoPen);
        p.drawEllipse(QPointF(16, 16), 4, 4);
        pen_color(kInk, 1.4);
        arrow(p, {4, 4}, {12, 12}, 4);
        arrow(p, {28, 28}, {20, 20}, 4);
    } else if (name == "combine" || name == "separate") {
        pen_color(kInk, 1.0);
        cube(p, QRectF(0, 6, 20, 20), kFill);
        cube(p, QRectF(12, 6, 20, 20), kOrange);
    } else if (name == "smooth") {
        QRadialGradient g(QPointF(12, 11), 16);
        g.setColorAt(0, kFill.lighter(130));
        g.setColorAt(1, kFill.darker(220));
        p.setBrush(g);
        p.setPen(QPen(kInk, 0.8));
        p.drawRoundedRect(QRectF(4, 4, 24, 24), 9, 9);
    } else if (name == "boolean") {
        p.setBrush(kFill.darker(140));
        p.setPen(Qt::NoPen);
        p.drawEllipse(QRectF(3, 6, 18, 18));
        p.setBrush(kOrange.darker(120));
        p.drawEllipse(QRectF(12, 9, 18, 18));
    } else if (name == "mirror") {
        pen_color(kInk, 1.0);
        p.setBrush(kFill.darker(140));
        p.drawPolygon(QPolygonF({{14, 6}, {4, 16}, {14, 26}}));
        p.setBrush(kOrange.darker(130));
        p.drawPolygon(QPolygonF({{18, 6}, {28, 16}, {18, 26}}));
        p.setPen(QPen(kInk, 1.0, Qt::DashLine));
        p.drawLine(QPointF(16, 3), QPointF(16, 29));
    } else if (name == "pause") {
        p.setBrush(kInk);
        p.setPen(Qt::NoPen);
        p.drawRect(QRectF(9, 7, 5, 18));
        p.drawRect(QRectF(18, 7, 5, 18));
    } else if (name == "play" || name == "playBack") {
        p.setBrush(kInk);
        p.setPen(Qt::NoPen);
        if (name == "play")
            p.drawPolygon(QPolygonF({{10, 7}, {25, 16}, {10, 25}}));
        else
            p.drawPolygon(QPolygonF({{22, 7}, {7, 16}, {22, 25}}));
    } else if (name == "joint") {
        // A bone: a filled wedge from the joint's ball to the next one, light enough to read on any row.
        p.setPen(QPen(QColor(30, 45, 90), 1.2));
        p.setBrush(QColor(150, 185, 255));
        p.drawPolygon(QPolygonF({{8, 20}, {24, 6}, {12, 24}}));
        p.setBrush(QColor(235, 240, 255));
        p.drawEllipse(QRectF(3, 18, 11, 11));
        p.drawEllipse(QRectF(21, 3, 7, 7));
    } else if (name == "ik") {
        p.setPen(QPen(QColor(90, 130, 230), 1.6));
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QRectF(3, 22, 6, 6));
        p.drawEllipse(QRectF(13, 6, 6, 6));
        p.drawLine(QPointF(7, 23), QPointF(15, 11));
        p.drawLine(QPointF(18, 11), QPointF(26, 24));
        p.setPen(QPen(QColor(220, 220, 255), 1.4, Qt::DashLine));
        p.drawLine(QPointF(6, 25), QPointF(26, 25));
        p.setPen(QPen(QColor(220, 220, 255), 1.6));
        p.drawLine(QPointF(22, 25), QPointF(30, 25));
        p.drawLine(QPointF(26, 21), QPointF(26, 29));
    } else if (name == "skin") {
        p.setPen(QPen(kInk, 1.0));
        p.setBrush(kFill.darker(120));
        p.drawRoundedRect(QRectF(4, 8, 24, 16), 6, 6);
        p.setPen(QPen(QColor(90, 130, 230), 1.8));
        p.drawLine(QPointF(8, 16), QPointF(24, 16));
        p.setBrush(QColor(90, 130, 230));
        p.drawEllipse(QPointF(8, 16), 2.5, 2.5);
        p.drawEllipse(QPointF(24, 16), 2.5, 2.5);
    } else if (name == "parentCon" || name == "pointCon" || name == "orientCon") {
        p.setPen(QPen(kInk, 1.2));
        p.setBrush(kFill.darker(140));
        p.drawRect(QRectF(4, 18, 10, 10));
        p.setBrush(kOrange.darker(110));
        p.drawEllipse(QRectF(19, 4, 10, 10));
        p.setPen(QPen(kGreen, 1.6, Qt::DashLine));
        p.drawLine(QPointF(10, 18), QPointF(22, 13));
        QFont f = p.font();
        f.setPixelSize(9);
        f.setBold(true);
        p.setFont(f);
        p.setPen(kInk);
        p.drawText(QRectF(16, 18, 16, 14), Qt::AlignCenter, name == "parentCon" ? "P" : name == "pointCon" ? "T" : "R");
    } else if (name == "graph") {
        p.setPen(QPen(QColor(110, 110, 110), 1));
        p.setBrush(QColor(55, 55, 55));
        p.drawRect(QRectF(3, 5, 26, 22));
        QPainterPath path;
        path.moveTo(5, 24);
        path.cubicTo(14, 24, 12, 8, 27, 8);
        p.setPen(QPen(QColor(232, 74, 74), 1.6));
        p.setBrush(Qt::NoBrush);
        p.drawPath(path);
    } else if (name == "cutKey") {
        p.setPen(QPen(QColor(220, 70, 70), 2.2));
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QRectF(4, 10, 11, 11));
        p.drawLine(QPointF(15, 15.5), QPointF(28, 15.5));
        p.setPen(QPen(kInk, 2));
        p.drawLine(QPointF(18, 6), QPointF(28, 26));
    } else if (name == "uvEditor" || name == "uvCut" || name == "uvSew" || name == "uvUnfold" || name == "uvAuto" || name == "uvPlanar" || name == "uvLayout") {
        p.setPen(QPen(QColor(110, 110, 110), 1));
        p.setBrush(QColor(78, 78, 78));
        p.drawRect(QRectF(3, 3, 26, 26));
        p.setPen(QPen(QColor(200, 200, 220), 1.2));
        p.setBrush(QColor(60, 105, 180, 160));
        if (name == "uvEditor") {
            p.drawRect(QRectF(7, 7, 8, 8));
            p.drawRect(QRectF(17, 7, 8, 8));
            p.drawRect(QRectF(7, 17, 8, 8));
        } else if (name == "uvCut" || name == "uvSew") {
            p.drawRect(QRectF(6, 8, 9, 16));
            p.drawRect(QRectF(name == "uvCut" ? 18 : 15, 8, 9, 16));
        } else if (name == "uvUnfold") {
            p.drawPolygon(QPolygonF({{6, 24}, {16, 6}, {26, 24}}));
        } else {
            p.drawRect(QRectF(6, 6, 20, 20));
        }
        QFont f = p.font();
        f.setPixelSize(8);
        p.setFont(f);
        p.setPen(QColor(240, 240, 240));
        QString t = name == "uvAuto" ? "A" : name == "uvPlanar" ? "P" : name == "uvLayout" ? "L" : "";
        if (!t.isEmpty()) p.drawText(QRectF(3, 3, 26, 26), Qt::AlignCenter, t);
    } else if (name == "autokey" || name == "key") {
        // A key: ring bow, shaft and teeth.
        QColor c = name == "autokey" ? QColor(200, 200, 200) : QColor(220, 70, 70);
        p.setPen(QPen(c, 2.2));
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QRectF(4, 10, 11, 11));
        p.drawLine(QPointF(15, 15.5), QPointF(28, 15.5));
        p.drawLine(QPointF(24, 15.5), QPointF(24, 21));
        p.drawLine(QPointF(28, 15.5), QPointF(28, 20));
    } else if (name == "channelBoxManips" || name == "channelBoxNoManips" || name == "channelBoxInvisibleManips") {
        // The Channel Box's manipulator states: a four-way move, a crossed-out one, a dashed one.
        const QColor c = name == "channelBoxInvisibleManips" ? QColor(150, 150, 150) : kInk;
        pen_color(c, 1.6);
        if (name == "channelBoxNoManips") {
            p.setBrush(Qt::NoBrush);
            p.drawRect(QRectF(10, 10, 12, 12));
            p.drawLine(QPointF(8, 8), QPointF(24, 24));
        } else {
            if (name == "channelBoxInvisibleManips") p.setPen(QPen(c, 1.6, Qt::DashLine, Qt::RoundCap));
            p.drawLine(QPointF(16, 5), QPointF(16, 27));
            p.drawLine(QPointF(5, 16), QPointF(27, 16));
            p.drawPolygon(QPolygonF({{16, 3}, {12, 9}, {20, 9}}));
            p.drawPolygon(QPolygonF({{16, 29}, {12, 23}, {20, 23}}));
            p.drawPolygon(QPolygonF({{3, 16}, {9, 12}, {9, 20}}));
            p.drawPolygon(QPolygonF({{29, 16}, {23, 12}, {23, 20}}));
        }
    } else if (name == "channelBoxSpeed" || name == "channelBoxSlowest" || name == "channelBoxSlow" || name == "channelBoxMedium" || name == "channelBoxFast") {
        // A speedometer, its needle at the setting.
        p.setBrush(Qt::NoBrush);
        pen_color(kInk, 1.5);
        p.drawArc(QRectF(5, 7, 22, 22), 200 * 16, 140 * 16);
        const QPointF end = name == "channelBoxSlowest" ? QPointF(9, 15)
                          : name == "channelBoxSlow" ? QPointF(12, 10)
                          : name == "channelBoxFast" ? QPointF(25, 9)
                          : QPointF(23, 11);
        p.drawLine(QPointF(16, 18), end);
        p.drawEllipse(QPointF(16, 18), 2, 2);
    } else if (name == "channelBoxHyperbolic") {
        // A hyperbola, the slider's curve.
        p.setBrush(Qt::NoBrush);
        p.setPen(QPen(kBlue, 2.4, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.drawLine(QPointF(5, 27), QPointF(11, 20));
        p.drawLine(QPointF(11, 20), QPointF(16, 13));
        p.drawLine(QPointF(16, 13), QPointF(21, 7));
        p.drawLine(QPointF(21, 7), QPointF(27, 5));
        p.drawEllipse(QPointF(16, 13), 1.8, 1.8);
    } else if (name == "animZeroKey" || name == "animZeroWeight" || name == "animFullWeight") {
        // The reference's weight keys: a 0 or 1 beside a key (and a weight slider for the weight ones).
        QFont f = p.font();
        f.setPixelSize(9);
        f.setBold(true);
        p.setFont(f);
        p.setPen(kInk);
        p.drawText(QRectF(1, 7, 10, 12), Qt::AlignCenter, name == "animFullWeight" ? "1" : "0");
        if (name == "animZeroKey") {
            p.setBrush(Qt::NoBrush);
            pen_color(kInk, 1.8);
            p.drawEllipse(QRectF(11, 8, 8, 8));
            p.drawLine(QPointF(19, 12), QPointF(30, 12));
            p.drawLine(QPointF(27, 12), QPointF(27, 17));
        } else {
            const bool full = name == "animFullWeight";
            p.setPen(QPen(kInk, 1.5, Qt::SolidLine, Qt::RoundCap));
            p.drawLine(QPointF(11, 19), QPointF(24, 19));
            p.setBrush(kBlue);
            p.setPen(QPen(QColor(35, 35, 35), 1.0));
            p.drawRect(QRectF(full ? 20 : 11, 14, 5, 10));
            pen_color(kGreen, 1.5);
            p.setBrush(Qt::NoBrush);
            p.drawEllipse(QRectF(21, 3, 6, 6));
            p.drawLine(QPointF(27, 6), QPointF(31, 6));
        }
    } else if (name == "animLayerLock" || name == "animLayerSolo" || name == "animLayerMute") {
        pen_color(name == "animLayerMute" ? QColor(180, 60, 60) : kInk, 1.8);
        p.setBrush(Qt::NoBrush);
        if (name == "animLayerLock") {
            p.drawArc(QRectF(10, 5, 12, 14), 0, 180 * 16);
            p.setBrush(kInk);
            p.setPen(Qt::NoPen);
            p.drawRoundedRect(QRectF(8, 13, 16, 13), 2, 2);
        } else if (name == "animLayerSolo") {
            p.drawRoundedRect(QRectF(7, 7, 18, 18), 2, 2);
            p.drawLine(QPointF(11, 16), QPointF(21, 16));
        } else {
            p.drawEllipse(QRectF(7, 7, 18, 18));
            p.drawLine(QPointF(11, 11), QPointF(21, 21));
        }
    } else if (name == "newLayerEmpty" || name == "newLayerSelected") {
        p.setBrush(QColor(70, 110, 170));
        p.setPen(QPen(kInk, 1.0));
        p.drawRect(QRectF(5, 10, 16, 13));
        p.setBrush(kInk);
        p.setPen(Qt::NoPen);
        if (name == "newLayerEmpty") {
            p.drawRect(QRectF(21, 4, 3, 11));
            p.drawRect(QRectF(17, 8, 11, 3));
        } else {
            p.drawPolygon(QPolygonF({{22, 6}, {30, 12}, {22, 18}}));
        }
    } else if (name == "layerNormal" || name == "layerTemplate" || name == "layerReference") {
        // A display layer's type: a filled layer, or an outlined one marked T or R.
        p.setBrush(name == "layerNormal" ? QColor(70, 110, 170) : Qt::NoBrush);
        p.setPen(QPen(kInk, 1.3));
        p.drawRect(QRectF(6, 8, 20, 16));
        if (name != "layerNormal") {
            QFont f = p.font();
            f.setPixelSize(9);
            f.setBold(true);
            p.setFont(f);
            p.setPen(kInk);
            p.drawText(QRectF(6, 8, 20, 16), Qt::AlignCenter, name == "layerTemplate" ? "T" : "R");
        }
    } else if (name == "moveUp" || name == "moveDown") {
        p.setBrush(QColor(70, 110, 170));
        p.setPen(QPen(kInk, 1.0));
        p.drawRect(QRectF(4, 13, 15, 12));
        p.setBrush(kInk);
        p.setPen(Qt::NoPen);
        if (name == "moveUp") p.drawPolygon(QPolygonF({{25, 4}, {31, 12}, {19, 12}}));
        else p.drawPolygon(QPolygonF({{25, 26}, {19, 18}, {31, 18}}));
    } else if (name == "menuArrow") {
        p.setBrush(kInk);
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({{8, 12}, {24, 12}, {16, 23}}));
    } else if (name == "quickSelect") {
        QPolygonF a({{9, 5}, {9, 25}, {14, 20}, {18, 28}, {21, 27}, {17, 19}, {24, 19}});
        p.setBrush(kBlue);
        p.setPen(QPen(QColor(30, 30, 30), 1.2));
        p.drawPolygon(a);
    } else if (name == "quickRename") {
        p.setBrush(kOrange);
        p.setPen(QPen(QColor(40, 40, 40), 1.2));
        p.drawPolygon(QPolygonF({{7, 25}, {9, 18}, {22, 5}, {27, 10}, {14, 23}}));
        p.setBrush(Qt::NoBrush);
        p.drawLine(QPointF(9, 18), QPointF(14, 23));
        p.setPen(QPen(kInk, 2));
        p.drawLine(QPointF(22, 5), QPointF(27, 10));
    } else if (name == "absolute" || name == "relative") {
        QFont f = p.font();
        f.setPixelSize(9);
        f.setBold(true);
        p.setFont(f);
        p.setPen(kInk);
        p.drawText(full, Qt::AlignCenter, name == "absolute" ? "Abs" : "Rel");
    } else if (name == "future") {
        p.setBrush(Qt::NoBrush);
        pen_color(kInk, 1.6);
        p.drawRect(QRectF(5, 8, 10, 16));
        arrow(p, QPointF(16, 16), QPointF(27, 16), 5);
    } else if (name == "constructHistory") {
        p.setBrush(Qt::NoBrush);
        pen_color(kInk, 1.6);
        p.drawArc(QRectF(7, 7, 18, 18), 30 * 16, 300 * 16);
        p.drawLine(QPointF(16, 16), QPointF(16, 10));
        p.drawLine(QPointF(16, 16), QPointF(21, 18));
    } else if (name == "particles") {
        p.setPen(Qt::NoPen);
        p.setBrush(kBlue);
        for (const QPointF& at : {QPointF(10, 12), QPointF(20, 9), QPointF(18, 21), QPointF(7, 23)}) p.drawEllipse(at, 3.2, 3.2);
        pen_color(kInk, 1.0);
        p.setBrush(Qt::NoBrush);
        p.drawLine(QPointF(10, 12), QPointF(20, 9));
        p.drawLine(QPointF(10, 12), QPointF(18, 21));
        p.drawLine(QPointF(18, 21), QPointF(7, 23));
    } else if (name == "stop") {
        p.setBrush(kInk);
        p.setPen(Qt::NoPen);
        p.drawRect(QRectF(9, 9, 14, 14));
    } else if (name == "first" || name == "last" || name == "prevKey" || name == "nextKey" || name == "prev" || name == "next") {
        p.setBrush(kInk);
        p.setPen(Qt::NoPen);
        bool back = name == "first" || name == "prevKey" || name == "prev";
        if (back) {
            p.translate(32, 0);
            p.scale(-1, 1);
        }
        p.drawPolygon(QPolygonF({{9, 8}, {20, 16}, {9, 24}}));
        if (name == "first" || name == "last") p.drawRect(QRectF(21, 8, 3, 16));
        if (name == "prevKey" || name == "nextKey") p.drawPolygon(QPolygonF({{17, 8}, {28, 16}, {17, 24}}));
    } else if (name == "playbackLoop") {
        // Two curved arrows: playback loops.
        pen_color(kInk, 2.0);
        p.setBrush(Qt::NoBrush);
        const QRectF loop_rect(6, 8, 20, 16);
        p.drawArc(loop_rect, 35 * 16, 125 * 16);
        p.drawArc(loop_rect, 215 * 16, 125 * 16);
        p.setBrush(kInk);
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({{23, 5}, {29, 11}, {22, 13}}));
        p.drawPolygon(QPolygonF({{9, 27}, {3, 21}, {10, 19}}));
    } else if (name == "speaker") {
        pen_color(kInk, 1.6);
        p.setBrush(kInk);
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({{3, 12}, {8, 12}, {14, 7}, {14, 25}, {8, 20}, {3, 20}}));
        p.setBrush(Qt::NoBrush);
        pen_color(kInk, 1.8);
        p.drawArc(QRectF(16, 11, 7, 10), -55 * 16, 110 * 16);
        p.drawArc(QRectF(20, 8, 8, 16), -55 * 16, 110 * 16);
    } else if (name == "clock") {
        pen_color(kInk, 1.8);
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QPointF(15, 16), 10, 10);
        p.drawLine(QPointF(15, 10), QPointF(15, 16));
        p.drawLine(QPointF(15, 16), QPointF(20, 19));
    } else if (name == "cutView") {
        pen_color(kOrange, 1.8);
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(5, 7, 22, 18));
        p.drawLine(QPointF(5, 13), QPointF(27, 13));
        p.drawLine(QPointF(5, 19), QPointF(27, 19));
        p.drawLine(QPointF(11, 7), QPointF(11, 25));
        p.drawLine(QPointF(21, 7), QPointF(21, 25));
    } else if (name == "bookmarkFlag") {
        // A pennant on a short staff: the Time Slider's bookmark button.
        pen_color(kInk, 1.8);
        p.drawLine(QPointF(7, 4), QPointF(7, 28));
        p.setBrush(kOrange);
        p.drawPolygon(QPolygonF({{8, 5}, {29, 11}, {8, 17}}));
        pen_color(kInk, 1.4);
        p.drawPolygon(QPolygonF({{8, 5}, {29, 11}, {8, 17}}));
        p.setBrush(kInk);
        p.setPen(Qt::NoPen);
        p.drawRect(QRectF(4, 26, 7, 2));
        pen_color(QColor(255, 255, 255), 1.8);
        p.drawLine(QPointF(21, 7), QPointF(21, 14));
        p.drawLine(QPointF(17, 10.5), QPointF(25, 10.5));
    } else if (name == "script") {
        p.setBrush(QColor(60, 60, 60));
        p.setPen(QPen(kInk, 1.0));
        p.drawRect(QRectF(3, 5, 26, 22));
        p.setPen(QPen(kGreen, 1.6));
        p.drawLine(QPointF(7, 11), QPointF(11, 15));
        p.drawLine(QPointF(11, 15), QPointF(7, 19));
        p.drawLine(QPointF(13, 20), QPointF(20, 20));
    } else if (name == "grid") {
        pen_color(kInk, 1.0);
        for (int i = 0; i < 5; ++i) {
            p.drawLine(QPointF(4 + i * 6, 4), QPointF(4 + i * 6, 28));
            p.drawLine(QPointF(4, 4 + i * 6), QPointF(28, 4 + i * 6));
        }
    } else if (name == "wireframe") {
        pen_color(kInk, 1.0);
        cube(p, QRectF(2, 2, 28, 28), kFill, false);
    } else if (name == "shaded") {
        pen_color(Qt::transparent, 0);
        cube(p, QRectF(2, 2, 28, 28), kFill);
    } else if (name == "textured") {
        // A checkered tile.
        p.fillRect(QRectF(4, 4, 24, 24), QColor(200, 200, 200));
        for (int y = 0; y < 2; y++)
            for (int x = 0; x < 2; x++)
                if ((x + y) % 2 == 0) p.fillRect(QRectF(4 + x * 12, 4 + y * 12, 12, 12), QColor(70, 110, 170));
    } else if (name == "wireOnShaded") {
        pen_color(kInk, 1.0);
        cube(p, QRectF(2, 2, 28, 28), kFill);
    } else if (name == "frameAll" || name == "frameSel") {
        p.setBrush(Qt::NoBrush);
        pen_color(kInk, 1.4);
        p.drawRect(QRectF(5, 5, 22, 22));
        if (name == "frameSel") {
            p.setBrush(kOrange);
            p.setPen(Qt::NoPen);
            p.drawRect(QRectF(12, 12, 8, 8));
        } else {
            p.setBrush(kFill);
            p.setPen(Qt::NoPen);
            p.drawRect(QRectF(8, 8, 6, 6));
            p.drawRect(QRectF(17, 16, 7, 7));
        }
    } else if (name == "options") {
        p.setBrush(Qt::NoBrush);
        pen_color(kInk, 1.2);
        p.drawRect(QRectF(8, 8, 16, 16));
    } else if (name == "visible") {
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QRectF(4, 10, 24, 12));
        p.setBrush(kInk);
        p.drawEllipse(QPointF(16, 16), 3.5, 3.5);
    } else if (name == "nurbsCurve" || name == "bezierCurve") {
        // A curve through its points.
        QPainterPath c(QPointF(4, 25));
        c.cubicTo(QPointF(8, 2), QPointF(22, 30), QPointF(28, 7));
        p.setBrush(Qt::NoBrush);
        pen_color(QColor(120, 200, 255), 2.6);
        p.drawPath(c);
        p.setPen(QPen(QColor(30, 30, 30), 1.0));
        p.setBrush(QColor(245, 245, 245));
        for (const QPointF& at : {QPointF(4, 25), QPointF(16, 16), QPointF(28, 7)}) p.drawRect(QRectF(at.x() - 2.5, at.y() - 2.5, 5, 5));
    } else if (name == "nurbsSurface") {
        // A curved patch with its isoparms.
        QPainterPath patch(QPointF(4, 22));
        patch.quadTo(QPointF(10, 6), QPointF(20, 5));
        patch.lineTo(QPointF(28, 12));
        patch.quadTo(QPointF(18, 14), QPointF(13, 28));
        patch.closeSubpath();
        p.setPen(QPen(QColor(25, 60, 90), 1.2));
        p.setBrush(QColor(110, 190, 235));
        p.drawPath(patch);
        p.setBrush(Qt::NoBrush);
        pen_color(QColor(25, 60, 90), 1.0);
        QPainterPath iso(QPointF(8.5, 25));
        iso.quadTo(QPointF(14, 10), QPointF(24, 8.5));
        p.drawPath(iso);
        p.drawLine(QPointF(9, 12), QPointF(18, 19));
    } else if (name == "annotationShape") {
        // A note with its pointer.
        p.setPen(QPen(QColor(40, 40, 40), 1.2));
        p.setBrush(QColor(250, 235, 150));
        p.drawRoundedRect(QRectF(9, 4, 20, 14), 2, 2);
        pen_color(QColor(60, 60, 60), 1.4);
        p.drawLine(QPointF(13, 9), QPointF(25, 9));
        p.drawLine(QPointF(13, 13), QPointF(22, 13));
        pen_color(QColor(250, 235, 150), 2.4);
        arrow(p, {14, 18}, {4, 28}, 5);
    } else if (name == "distanceDimShape") {
        // A measure between two points.
        pen_color(QColor(240, 240, 240), 2.2);
        p.drawLine(QPointF(5, 20), QPointF(27, 20));
        p.drawLine(QPointF(5, 14), QPointF(5, 26));
        p.drawLine(QPointF(27, 14), QPointF(27, 26));
        pen_color(QColor(250, 215, 90), 2.0);
        p.drawLine(QPointF(11, 20), QPointF(11, 16));
        p.drawLine(QPointF(16, 20), QPointF(16, 13));
        p.drawLine(QPointF(21, 20), QPointF(21, 16));
    } else if (name == "seOpenScript") {
        p.setPen(Qt::NoPen);
        p.setBrush(kSeTeal);
        p.drawRect(QRectF(12, 2, 15, 12));
        p.setBrush(QColor(42, 94, 102));
        p.drawRect(QRectF(14, 5, 10, 2));
        p.drawRect(QRectF(14, 8, 7, 2));
        p.setBrush(kSePaper);
        p.drawPolygon(QPolygonF({{5, 7}, {25, 7}, {25, 28}, {11, 28}, {5, 22}}));
        p.setBrush(QColor(150, 150, 150));
        p.drawPolygon(QPolygonF({{5, 22}, {11, 28}, {11, 22}}));
    } else if (name == "seSourceScript") {
        p.setPen(Qt::NoPen);
        p.setBrush(kSePaper);
        p.drawPolygon(QPolygonF({{4, 5}, {23, 5}, {23, 25}, {10, 25}, {4, 19}}));
        p.setBrush(QColor(150, 150, 150));
        p.drawPolygon(QPolygonF({{4, 19}, {10, 25}, {10, 19}}));
        p.setBrush(kSeTeal);
        p.drawPolygon(QPolygonF({{18, 18}, {29, 23}, {18, 28}}));
    } else if (name == "seSaveScript") {
        p.setPen(Qt::NoPen);
        p.setBrush(kSePaper);
        p.drawPolygon(QPolygonF({{5, 5}, {23, 5}, {27, 9}, {27, 27}, {5, 27}}));
        p.setBrush(QColor(105, 105, 105));
        p.drawRect(QRectF(10, 5, 11, 5));
        p.setBrush(QColor(80, 80, 80));
        p.drawRect(QRectF(9, 17, 13, 10));
        p.setBrush(QColor(170, 170, 170));
        p.drawRect(QRectF(11, 19, 9, 2));
    } else if (name == "seSaveToShelf") {
        p.setPen(Qt::NoPen);
        p.setBrush(kSePaper);
        p.drawPolygon(QPolygonF({{8, 3}, {23, 3}, {26, 6}, {26, 19}, {8, 19}}));
        p.setBrush(QColor(105, 105, 105));
        p.drawRect(QRectF(12, 3, 9, 4));
        p.setBrush(QColor(80, 80, 80));
        p.drawRect(QRectF(11, 11, 11, 6));
        p.setBrush(kSeTeal);
        p.drawRect(QRectF(4, 20, 24, 7));
        p.setBrush(QColor(30, 70, 76));
        for (int i = 0; i < 4; ++i) p.drawEllipse(QPointF(8 + i * 5, 23.5), 1.1, 1.1);
    } else if (name == "seClearHistory") {
        p.setPen(QPen(kSePaper, 1.6));
        p.setBrush(Qt::NoBrush);
        p.drawPolyline(QPolygonF({{5, 6}, {5, 26}, {25, 26}, {25, 7}, {23, 5}, {16, 5}}));
        p.setPen(Qt::NoPen);
        p.setBrush(kSeTeal);
        p.drawRect(QRectF(8, 8, 14, 5));
        p.setBrush(kSePaper);
        for (int i = 0; i < 4; ++i) p.drawRect(QRectF(8 + i * 5, 21, 3, 2));
        p.setPen(QPen(kSePaper, 2.2));
        p.drawLine(QPointF(21, 1), QPointF(29, 9));
        p.drawLine(QPointF(21, 9), QPointF(29, 1));
    } else if (name == "seClearInput") {
        p.setPen(QPen(kSePaper, 1.6));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4, 5, 21, 21));
        p.setPen(Qt::NoPen);
        p.setBrush(kSePaper);
        for (int i = 0; i < 4; ++i) p.drawRect(QRectF(7 + i * 5, 7, 3, 2));
        p.setBrush(kSeTeal);
        p.drawRect(QRectF(7, 12, 15, 6));
        p.setPen(QPen(kSePaper, 2.2));
        p.drawLine(QPointF(21, 20), QPointF(30, 29));
        p.drawLine(QPointF(21, 29), QPointF(30, 20));
    } else if (name == "seClearAll") {
        p.setPen(QPen(kSePaper, 1.6));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4, 5, 21, 21));
        p.setPen(Qt::NoPen);
        p.setBrush(kSeTeal);
        p.drawRect(QRectF(7, 9, 13, 4));
        p.drawRect(QRectF(7, 16, 13, 4));
        p.setPen(QPen(kSePaper, 2.2));
        p.drawLine(QPointF(21, 1), QPointF(30, 10));
        p.drawLine(QPointF(21, 10), QPointF(30, 1));
    } else if (name == "seShowHistory") {
        p.setPen(QPen(kSePaper, 1.6));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4, 5, 23, 22));
        p.setPen(Qt::NoPen);
        p.setBrush(kSeTeal);
        p.drawRect(QRectF(7, 8, 17, 5));
        p.setBrush(kSePaper);
        for (int i = 0; i < 4; ++i) p.drawRect(QRectF(7 + i * 5, 21, 3, 2));
    } else if (name == "seShowInput") {
        p.setPen(QPen(kSePaper, 1.6));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4, 5, 23, 22));
        p.setPen(Qt::NoPen);
        p.setBrush(kSePaper);
        for (int i = 0; i < 4; ++i) p.drawRect(QRectF(7 + i * 5, 8, 3, 2));
        p.setBrush(kSeTeal);
        p.drawRect(QRectF(7, 16, 17, 5));
    } else if (name == "seShowBoth") {
        p.setPen(QPen(kSePaper, 1.6));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4, 5, 23, 22));
        p.setPen(Qt::NoPen);
        p.setBrush(kSeTeal);
        p.drawRect(QRectF(7, 8, 17, 5));
        p.drawRect(QRectF(7, 17, 17, 5));
    } else if (name == "seEchoCommands") {
        p.setPen(QPen(kSePaper, 1.6));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(4, 4, 20, 19));
        p.setPen(Qt::NoPen);
        p.setBrush(kSeTeal);
        p.drawRect(QRectF(7, 7, 14, 13));
        p.setBrush(QColor(34, 76, 82));
        p.drawRect(QRectF(9, 10, 8, 2));
        p.drawRect(QRectF(9, 14, 5, 2));
        p.setBrush(kSeTeal);
        p.drawPolygon(QPolygonF({{19, 18}, {29, 23}, {19, 28}}));
    } else if (name == "seShowLineNumbers") {
        p.setPen(Qt::NoPen);
        QFont f = p.font();
        f.setPixelSize(11);
        f.setBold(true);
        p.setFont(f);
        p.setPen(kSePaper);
        for (int i = 0; i < 3; ++i) p.drawText(QRectF(0, 3 + i * 8, 9, 8), Qt::AlignCenter, QString::number(i + 1));
        p.setPen(Qt::NoPen);
        p.setBrush(kSeTeal);
        for (int i = 0; i < 3; ++i) p.drawRect(QRectF(11, 4 + i * 8, 16, 4));
    } else if (name == "seExecuteAll") {
        p.setPen(Qt::NoPen);
        p.setBrush(kSeTeal);
        p.drawPolygon(QPolygonF({{7, 9}, {17, 16}, {7, 23}}));
        p.drawPolygon(QPolygonF({{16, 9}, {26, 16}, {16, 23}}));
    } else if (name == "seExecute") {
        p.setPen(Qt::NoPen);
        p.setBrush(kSeTeal);
        p.drawPolygon(QPolygonF({{9, 6}, {27, 16}, {9, 26}}));
    } else if (name == "seSearchDown" || name == "seSearchUp") {
        p.setBrush(Qt::NoBrush);
        pen_color(kSeTeal, 2.2);
        p.drawEllipse(QPointF(13, 13), 7, 7);
        p.drawLine(QPointF(18, 18), QPointF(24, 24));
        const bool up = name == "seSearchUp";
        pen_color(kSePaper, 2.0);
        p.drawLine(QPointF(25, up ? 10 : 3), QPointF(25, up ? 3 : 10));
        p.drawPolyline(QPolygonF({{22.0, up ? 6.0 : 7.0}, {25.0, up ? 3.0 : 10.0}, {28.0, up ? 6.0 : 7.0}}));
    } else if (name == "seGotoLine") {
        p.setPen(QPen(kSePaper, 2.2));
        p.setBrush(Qt::NoBrush);
        p.drawPolyline(QPolygonF({{7, 5}, {7, 18}, {12, 18}}));
        p.setBrush(kSePaper);
        p.setPen(Qt::NoPen);
        p.drawPolygon(QPolygonF({{12, 14}, {18, 18}, {12, 22}}));
        p.setBrush(kSeTeal);
        p.drawRect(QRectF(19, 6, 9, 3));
        p.drawRect(QRectF(19, 17, 9, 3));
        p.drawRect(QRectF(19, 23, 9, 3));
    } else if (name == "seMenuSearch") {
        p.setBrush(Qt::NoBrush);
        pen_color(kSePaper, 2.4);
        p.drawEllipse(QPointF(14, 13), 7, 7);
        p.drawLine(QPointF(19, 18), QPointF(26, 25));
    } else if (name == "seMenuHelp") {
        p.setBrush(Qt::NoBrush);
        pen_color(kSePaper, 2.0);
        p.drawEllipse(QPointF(16, 16), 10, 10);
        QFont f = p.font();
        f.setPixelSize(15);
        f.setBold(true);
        p.setFont(f);
        p.setPen(kSePaper);
        p.drawText(QRectF(6, 6, 20, 20), Qt::AlignCenter, "?");
    } else if (name == "seTabClose") {
        pen_color(kSePaper, 2.6);
        p.drawLine(QPointF(6, 6), QPointF(19, 19));
        p.drawLine(QPointF(19, 6), QPointF(6, 19));
    } else if (name == "sePythonTab") {
        p.setPen(Qt::NoPen);
        p.setBrush(QColor(55, 118, 171));
        p.drawRoundedRect(QRectF(4, 2, 20, 12), 4, 4);
        p.drawRoundedRect(QRectF(4, 8, 10, 14), 4, 4);
        p.setBrush(QColor(255, 212, 59));
        p.drawRoundedRect(QRectF(8, 18, 20, 12), 4, 4);
        p.drawRoundedRect(QRectF(18, 10, 10, 16), 4, 4);
        p.setBrush(QColor(255, 255, 255));
        p.drawEllipse(QPointF(9, 7.5), 2.0, 2.0);
        p.setBrush(QColor(30, 30, 30));
        p.drawEllipse(QPointF(9, 7.5), 0.9, 0.9);
        p.drawEllipse(QPointF(23, 24), 1.2, 1.2);
    } else if (name == "seMelTab") {
        p.setPen(QPen(kSePaper, 1.2));
        p.setBrush(QColor(46, 92, 130));
        p.drawRect(QRectF(3, 3, 26, 26));
        QFont f = p.font();
        f.setPixelSize(9);
        f.setBold(true);
        p.setFont(f);
        p.setPen(QColor(190, 225, 245));
        p.drawText(QRectF(2, 2, 28, 28), Qt::AlignCenter, "MEL");
    } else if (name == "bakeRefresh") {
        // A revolving pair of arrows in the same line weight and palette as the other tool icons.
        p.setBrush(Qt::NoBrush);
        pen_color(kBlue, 2.0);
        p.drawArc(QRectF(5, 5, 22, 22), 25 * 16, 145 * 16);
        p.drawArc(QRectF(5, 5, 22, 22), 205 * 16, 145 * 16);
        pen_color(kInk, 1.8);
        arrow(p, QPointF(8.0, 21.0), QPointF(5.0, 18.0), 5.0);
        arrow(p, QPointF(24.0, 11.0), QPointF(27.0, 14.0), 5.0);
    } else if (draw_more(name, p)) {
        // Drawn in icons_more.cpp.
    } else if (draw_render_icon(name, p)) {
        // Drawn in icons_render.cpp.
    } else if (draw_shelf_icon(name, p)) {
        // Drawn in icons_shelf.cpp.
    } else {
        // Fallback: the name's initials in a box.
        p.setBrush(QColor(80, 80, 80));
        p.setPen(QPen(QColor(120, 120, 120), 1.0));
        p.drawRoundedRect(QRectF(2, 2, 28, 28), 4, 4);
        QFont f = p.font();
        f.setPixelSize(11);
        f.setBold(true);
        p.setFont(f);
        p.setPen(kInk);
        QString t = name.left(1).toUpper();
        for (QChar c : name.mid(1))
            if (c.isUpper()) t += c;
        p.drawText(full, Qt::AlignCenter, t.left(3));
    }
    return pm;
}

} // namespace

namespace {

// The icons are drawn in light ink for the dark interface. On a light theme their greys are turned over (light to
// dark, dark to light) so the line work reads; colours are kept and only darkened a little.
QImage for_light(const QPixmap& pm) {
    QImage im = pm.toImage().convertToFormat(QImage::Format_ARGB32);
    for (int y = 0; y < im.height(); ++y) {
        auto* row = reinterpret_cast<QRgb*>(im.scanLine(y));
        for (int x = 0; x < im.width(); ++x) {
            const QRgb px = row[x];
            const int a = qAlpha(px);
            if (a == 0) continue;
            QColor c = QColor::fromRgba(px);
            float h, sat, l, al;
            c.getHslF(&h, &sat, &l, &al);
            if (sat < 0.22f) l = 1.0f - l * 0.9f;
            else l = l * 0.82f;
            c.setHslF(h, sat, std::clamp(l, 0.0f, 1.0f), al);
            row[x] = c.rgba();
        }
    }
    return im;
}

bool light_interface() { return QGuiApplication::palette().color(QPalette::Window).lightnessF() > 0.5; }

// Draws the icon at the size asked each time it is shown, for the theme in use then.
class Engine : public QIconEngine {
public:
    explicit Engine(const QString& name) : name_(name) {}
    QIconEngine* clone() const override { return new Engine(name_); }
    void paint(QPainter* p, const QRect& rect, QIcon::Mode mode, QIcon::State state) override {
        const qreal dpr = p->device() ? p->device()->devicePixelRatioF() : 1.0;
        QPixmap pm = pixmap(rect.size() * dpr, mode, state);
        pm.setDevicePixelRatio(dpr);
        p->drawPixmap(rect, pm);
    }
    QPixmap pixmap(const QSize& size, QIcon::Mode mode, QIcon::State) override {
        const int s = qMax(1, qMin(size.width(), size.height()));
        const bool light = light_interface();
        const QString key = name_ + "@" + QString::number(s) + (light ? "L" : "D") + QString::number(int(mode == QIcon::Disabled));
        auto it = cache().find(key);
        if (it != cache().end()) return *it;
        QPixmap pm = draw(name_, s);
        if (light) pm = QPixmap::fromImage(for_light(pm));
        if (mode == QIcon::Disabled) {
            QPixmap faded(pm.size());
            faded.fill(Qt::transparent);
            QPainter fp(&faded);
            fp.setOpacity(0.35);
            fp.drawPixmap(0, 0, pm);
            fp.end();
            pm = faded;
        }
        cache().insert(key, pm);
        return pm;
    }
    QSize actualSize(const QSize& size, QIcon::Mode, QIcon::State) override { return size; }

private:
    static QHash<QString, QPixmap>& cache() {
        static QHash<QString, QPixmap> c;
        return c;
    }
    QString name_;
};

class DrawEngine : public QIconEngine {
public:
    explicit DrawEngine(std::function<QPixmap(const QSize&)> draw) : draw_(std::move(draw)) {}
    QIconEngine* clone() const override { return new DrawEngine(draw_); }
    void paint(QPainter* p, const QRect& rect, QIcon::Mode mode, QIcon::State state) override {
        const qreal dpr = p->device() ? p->device()->devicePixelRatioF() : 1.0;
        QPixmap pm = pixmap(rect.size() * dpr, mode, state);
        pm.setDevicePixelRatio(dpr);
        p->drawPixmap(rect, pm);
    }
    QPixmap pixmap(const QSize& size, QIcon::Mode mode, QIcon::State) override {
        const QSize s(qMax(1, size.width()), qMax(1, size.height()));
        const bool light = light_interface();
        const QString key = QString::number(s.width()) + "x" + QString::number(s.height()) + (light ? "L" : "D") + QString::number(int(mode == QIcon::Disabled));
        auto it = cache_.find(key);
        if (it != cache_.end()) return *it;
        QPixmap pm = draw_(s);
        if (light) pm = QPixmap::fromImage(for_light(pm));
        if (mode == QIcon::Disabled) {
            QPixmap faded(pm.size());
            faded.fill(Qt::transparent);
            QPainter fp(&faded);
            fp.setOpacity(0.35);
            fp.drawPixmap(0, 0, pm);
            fp.end();
            pm = faded;
        }
        cache_.insert(key, pm);
        return pm;
    }
    QSize actualSize(const QSize& size, QIcon::Mode, QIcon::State) override { return size; }
private:
    QHash<QString, QPixmap> cache_;
    std::function<QPixmap(const QSize&)> draw_;
};

} // namespace

QIcon icon(const QString& name, int) {
    return QIcon(new Engine(name));
}

// An icon with a dark edge round what it draws, so it reads on the row's own colour and on the selection's.
QIcon outlined_icon(const QIcon& ic, qreal dpr) {
    QPixmap src = ic.pixmap(QSize(16, 16), dpr);
    QImage shadow(src.size(), QImage::Format_ARGB32_Premultiplied);
    shadow.fill(Qt::transparent);
    {
        QPainter p(&shadow);
        p.drawPixmap(0, 0, src);
        p.setCompositionMode(QPainter::CompositionMode_SourceIn);
        p.fillRect(shadow.rect(), QColor(20, 20, 20, 235));
    }
    QPixmap out(src.size());
    out.setDevicePixelRatio(src.devicePixelRatio());
    out.fill(Qt::transparent);
    {
        QPainter p(&out);
        const qreal o = 1.0 / src.devicePixelRatio() * qMax(1.0, dpr * 0.75);
        shadow.setDevicePixelRatio(src.devicePixelRatio());
        for (const QPointF& d : {QPointF(-o, 0), QPointF(o, 0), QPointF(0, -o), QPointF(0, o)}) p.drawImage(d, shadow);
        p.drawPixmap(0, 0, src);
    }
    QIcon made;
    made.addPixmap(out, QIcon::Normal);
    made.addPixmap(out, QIcon::Selected);
    return made;
}

QIcon themed_icon(const std::function<QPixmap(const QSize&)>& draw) {
    return QIcon(new DrawEngine(draw));
}

} // namespace az
