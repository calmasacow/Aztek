// The shelves' icons that icons.cpp and icons_more.cpp don't have: what the button works on, with a mark for what it does.
#include <QHash>
#include <QPainter>
#include <QPainterPath>
#include <QPolygonF>
#include <QString>
#include <cmath>
#include <numbers>

namespace az {

namespace {
const QColor kInk(215, 215, 215);
const QColor kDim(125, 130, 140);
const QColor kFill(110, 135, 165);
const QColor kBlue(95, 160, 220);
const QColor kOrange(240, 160, 50);
const QColor kGreen(110, 200, 120);
const QColor kRed(220, 90, 80);

void pen(QPainter& p, const QColor& c, double w = 1.6) {
    p.setPen(QPen(c, w, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
    p.setBrush(Qt::NoBrush);
}

QPolygonF ring(double r, int n, double from = -90, QPointF c = {16, 16}) {
    QPolygonF out;
    for (int i = 0; i < n; ++i) {
        const double a = (from + 360.0 * i / n) * std::numbers::pi / 180.0;
        out << c + QPointF(r * std::cos(a), r * std::sin(a));
    }
    return out;
}

// A curved patch with its isoparms.
void surface(QPainter& p, const QColor& fill = kFill.darker(150)) {
    QPainterPath s(QPointF(3, 20));
    s.quadTo(QPointF(8, 6), QPointF(18, 7));
    s.lineTo(29, 12);
    s.quadTo(QPointF(20, 14), QPointF(16, 27));
    s.closeSubpath();
    p.setBrush(fill);
    p.setPen(QPen(kInk, 1.1));
    p.drawPath(s);
    p.setPen(QPen(kDim, 0.9));
    p.setBrush(Qt::NoBrush);
    for (double t : {0.34, 0.67}) {
        QPainterPath i(QPointF(3 + 13 * t, 20 + 7 * t));
        i.quadTo(QPointF(8 + 12 * t, 6 + 8 * t), QPointF(18 + 11 * t, 7 + 5 * t));
        p.drawPath(i);
    }
}

void curve(QPainter& p, const QColor& c = kInk) {
    pen(p, c, 2.0);
    QPainterPath s(QPointF(3, 24));
    s.cubicTo(QPointF(8, 4), QPointF(18, 30), QPointF(26, 9));
    p.drawPath(s);
}

void hair(QPainter& p, const QColor& c = kInk) {
    for (int k = 0; k < 4; ++k) {
        pen(p, k == 1 ? c : c.darker(130), 1.6);
        const double x = 5 + k * 6;
        QPainterPath s(QPointF(x, 28));
        s.cubicTo(QPointF(x - 3, 20), QPointF(x + 5, 14), QPointF(x + 1, 5));
        p.drawPath(s);
    }
}

void cloth(QPainter& p, const QColor& fill) {
    QPainterPath s(QPointF(3, 9));
    s.quadTo(QPointF(16, 3), QPointF(29, 9));
    s.lineTo(27, 26);
    s.quadTo(QPointF(23, 20), QPointF(20, 27));
    s.quadTo(QPointF(16, 20), QPointF(12, 27));
    s.quadTo(QPointF(8, 20), QPointF(5, 26));
    s.closeSubpath();
    p.setBrush(fill);
    p.setPen(QPen(kInk, 1.1));
    p.drawPath(s);
}

void cylinder(QPainter& p, const QColor& fill) {
    // A stack of discs: a cache.
    p.setPen(QPen(kInk, 1.0));
    p.setBrush(fill);
    for (int k = 2; k >= 0; --k) {
        const double y = 6 + k * 7;
        QPainterPath s;
        s.moveTo(5, y);
        s.lineTo(5, y + 4);
        s.arcTo(QRectF(5, y, 18, 8), 180, 180);
        s.lineTo(23, y);
        p.drawPath(s);
        p.drawEllipse(QRectF(5, y - 4, 18, 8));
    }
}

void picture(QPainter& p) {
    p.setPen(QPen(kInk, 1.2));
    p.setBrush(QColor(60, 75, 95));
    p.drawRect(QRectF(3, 8, 20, 15));
    p.drawRect(QRectF(6, 5, 20, 15));
    p.setPen(Qt::NoPen);
    p.setBrush(kOrange);
    p.drawEllipse(QRectF(18, 7, 5, 5));
    p.setBrush(kGreen.darker(140));
    p.drawPolygon(QPolygonF({{6.6, 19.4}, {12, 11}, {18, 19.4}}));
}

void quads(QPainter& p, const QColor& a, const QColor& b) {
    p.setPen(QPen(kInk, 1.1));
    p.setBrush(a);
    p.drawPolygon(QPolygonF({{3, 9}, {16, 6}, {16, 25}, {3, 24}}));
    p.setBrush(b);
    p.drawPolygon(QPolygonF({{16, 6}, {29, 10}, {29, 23}, {16, 25}}));
}

// The mark in the lower right corner.
void mark(QPainter& p, char what) {
    p.setPen(Qt::NoPen);
    p.setBrush(QColor(35, 38, 42, 210));
    p.drawEllipse(QPointF(24.5, 24.5), 7, 7);
    const QColor c = what == 'x' || what == '-' ? kRed : what == '+' || what == 'v' || what == '>' ? kGreen : kOrange;
    pen(p, c, 2.2);
    if (what == '+' || what == '-') p.drawLine(QPointF(20.5, 24.5), QPointF(28.5, 24.5));
    if (what == '+') p.drawLine(QPointF(24.5, 20.5), QPointF(24.5, 28.5));
    if (what == 'x') {
        p.drawLine(QPointF(21.5, 21.5), QPointF(27.5, 27.5));
        p.drawLine(QPointF(27.5, 21.5), QPointF(21.5, 27.5));
    }
    if (what == 'v') p.drawPolyline(QPolygonF({{21, 25}, {23.6, 27.6}, {28.2, 21.6}}));
    if (what == '>') {
        p.setBrush(c);
        p.drawPolygon(QPolygonF({{22.5, 21}, {28, 24.5}, {22.5, 28}}));
    }
    if (what == 'o') p.drawEllipse(QPointF(24.5, 24.5), 3.4, 3.4);
    if (what == '=') {
        p.drawLine(QPointF(21, 23), QPointF(28, 23));
        p.drawLine(QPointF(21, 26.5), QPointF(28, 26.5));
    }
    if (what == 'b') {
        // A brush: its handle and its head.
        pen(p, kInk, 2.0);
        p.drawLine(QPointF(25, 24), QPointF(28.6, 20.4));
        p.setPen(Qt::NoPen);
        p.setBrush(c);
        p.drawPolygon(QPolygonF({{20.4, 28.6}, {21.4, 24.4}, {23.6, 22.8}, {26.2, 25.4}, {24.6, 27.6}}));
    }
    if (what == '#') {
        pen(p, c, 1.3);
        p.drawRect(QRectF(20.5, 20.5, 8, 8));
        p.drawLine(QPointF(24.5, 20.5), QPointF(24.5, 28.5));
        p.drawLine(QPointF(20.5, 24.5), QPointF(28.5, 24.5));
    }
    if (what == '/') {
        // Scissors, near enough: two blades over a cut.
        p.drawLine(QPointF(21, 28), QPointF(28, 21));
        pen(p, kInk, 1.4);
        p.drawLine(QPointF(21, 21), QPointF(28, 28));
    }
    if (what == 'e') {
        // An arrow drawn out.
        p.drawLine(QPointF(20.5, 28.5), QPointF(28, 21));
        p.drawPolyline(QPolygonF({{23.5, 21}, {28, 21}, {28, 25.5}}));
    }
    if (what == 'k') {
        p.setBrush(c);
        p.setPen(Qt::NoPen);
        p.drawPolygon(ring(4.5, 4, -90, {24.5, 24.5}));
    }
}

void letters(QPainter& p, const QString& s, const QColor& c, int size) {
    QFont f = p.font();
    f.setPixelSize(size);
    f.setBold(true);
    p.setFont(f);
    p.setPen(c.darker(190));
    p.drawText(QRectF(1.5, 2.5, 32, 32), Qt::AlignCenter, s);
    p.setPen(c);
    p.drawText(QRectF(0, 0, 32, 32), Qt::AlignCenter, s);
}
} // namespace

bool draw_shelf_icon(const QString& name, QPainter& p) {
    // What a mark is put on: a base drawing and its mark.
    struct Marked { char base; char mark; };
    static const QHash<QString, Marked> marked{
        {"insertKnot", {'c', '+'}}, {"extendCurve", {'c', 'e'}}, {"addPoints", {'c', 'k'}},
        {"attachSurface", {'s', '='}}, {"detachSurface", {'s', '/'}}, {"openCloseSurface", {'s', 'o'}}, {"insertIsoparm", {'s', '+'}}, {"extendSurface", {'s', 'e'}},
        {"rebuildSurface", {'s', '#'}}, {"trim", {'s', 'x'}}, {"untrim", {'s', 'v'}},
        {"createHair", {'h', '+'}}, {"scaleHair", {'h', 'e'}}, {"dynamicCurves", {'c', '>'}}, {"hairCurrent", {'h', '>'}}, {"hairStart", {'g', '>'}}, {"hairRest", {'b', '>'}},
        {"hairStartFrom", {'g', '='}}, {"hairRestFrom", {'b', '='}}, {"hairSelect", {'h', 'v'}}, {"hairSelectStart", {'g', 'v'}}, {"hairSelectRest", {'b', 'v'}},
        {"hairSelectStartEnd", {'g', 'o'}}, {"hairSelectRestEnd", {'b', 'o'}}, {"hairSelectSystem", {'h', 'k'}}, {"hairCurrentRest", {'h', 'o'}},
        {"removeCloth", {'n', 'x'}}, {"clothInput", {'i', '#'}}, {"clothCurrent", {'n', '#'}}, {"initialState", {'n', 'v'}}, {"clearInitialState", {'i', 'x'}},
        {"deleteCache", {'d', 'x'}}, {"enableCache", {'d', 'v'}}, {"disableCache", {'d', '-'}}, {"replaceCache", {'d', '='}},
        {"batchRender", {'p', '>'}}, {"batchCancel", {'p', 'x'}}, {"batchShow", {'p', 'o'}}, {"renderSequence", {'p', '+'}}, {"renderDiagnostics", {'p', 'v'}}, {"playblast", {'p', 'k'}},
        {"extract", {'q', 'e'}}, {"smartExtrude", {'q', '>'}}, {"duplicateFace", {'q', '+'}}, {"polyCollapse", {'q', 'x'}}, {"targetWeld", {'q', 'o'}}, {"retopologize", {'q', '#'}},
        {"motionTrail", {'t', 'k'}}, {"motionTrailEditor", {'t', '#'}},
        {"emitFromObject", {'m', '+'}}, {"materialAttributes", {'M', '#'}},
        {"curveEdit", {'c', 'o'}}, {"surfaceEdit", {'s', 'k'}}, {"sculptGeometry", {'s', 'b'}}, {"paint3d", {'M', 'b'}}, {"paintFollicles", {'h', 'b'}}};
    if (marked.contains(name)) {
        const Marked m = marked[name];
        switch (m.base) {
        case 'c': curve(p); break;
        case 's': surface(p); break;
        case 'h': hair(p, kOrange); break;
        case 'g': hair(p, kGreen); break;
        case 'b': hair(p, kBlue); break;
        case 'n': cloth(p, QColor(90, 130, 190)); break;
        case 'i': cloth(p, QColor(95, 98, 105)); break;
        case 'd': cylinder(p, kFill.darker(140)); break;
        case 'p': picture(p); break;
        case 'q': quads(p, kFill.darker(160), kOrange.darker(140)); break;
        case 't':
            curve(p, kRed);
            p.setPen(Qt::NoPen);
            p.setBrush(kInk);
            for (QPointF q : {QPointF(3, 24), QPointF(9.4, 16.5), QPointF(17, 18), QPointF(26, 9)}) p.drawEllipse(q, 1.8, 1.8);
            break;
        case 'm':
            quads(p, kFill.darker(160), kFill.darker(140));
            p.setPen(Qt::NoPen);
            p.setBrush(kInk);
            for (QPointF q : {QPointF(8, 4), QPointF(14, 2.5), QPointF(20, 3.5), QPointF(26, 6)}) p.drawEllipse(q, 1.4, 1.4);
            break;
        default: {
            QRadialGradient g(QPointF(12, 11), 16);
            g.setColorAt(0, QColor(170, 200, 235));
            g.setColorAt(1, QColor(40, 60, 90));
            p.setPen(Qt::NoPen);
            p.setBrush(g);
            p.drawEllipse(QRectF(4, 4, 24, 24));
        }
        }
        mark(p, m.mark);
        return true;
    }
    if (name == "platonic") {
        p.setPen(QPen(kInk, 1.0));
        p.setBrush(kFill.darker(140));
        const QPolygonF o = ring(13, 6);
        p.drawPolygon(o);
        const QPolygonF t = ring(7.5, 3);
        p.setBrush(kFill);
        p.drawPolygon(t);
        for (int i = 0; i < 6; ++i)
            for (int j = 0; j < 3; ++j)
                if (QLineF(o[i], t[j]).length() < 13) p.drawLine(o[i], t[j]);
        return true;
    }
    if (name == "superEllipse") {
        QLinearGradient g(6, 4, 26, 30);
        g.setColorAt(0, kFill.lighter(130));
        g.setColorAt(1, kFill.darker(200));
        p.setBrush(g);
        p.setPen(QPen(kInk, 0.8));
        QPainterPath s;
        for (int i = 0; i <= 60; ++i) {
            const double a = i * std::numbers::pi / 30, c = std::cos(a), d = std::sin(a);
            const QPointF q(16 + 12.5 * std::copysign(std::sqrt(std::abs(c)), c), 16 + 12.5 * std::copysign(std::sqrt(std::abs(d)), d));
            if (i) s.lineTo(q);
            else s.moveTo(q);
        }
        p.drawPath(s);
        return true;
    }
    if (name == "sweepMesh") {
        pen(p, kFill, 9);
        QPainterPath s(QPointF(8, 25));
        s.cubicTo(QPointF(8, 8), QPointF(22, 26), QPointF(24, 8));
        p.drawPath(s);
        pen(p, kInk, 1.4);
        p.drawPath(s);
        p.setBrush(kOrange);
        p.drawEllipse(QPointF(24, 8), 4.5, 2.6);
        return true;
    }
    if (name == "typeMesh") {
        letters(p, "T", kOrange, 28);
        return true;
    }
    if (name == "svgMesh") {
        letters(p, "SVG", kOrange, 14);
        return true;
    }
    if (name == "poseEditor") {
        // An arm at rest and the same arm bent.
        pen(p, kDim, 3.2);
        p.drawPolyline(QPolygonF({{5, 25}, {15, 21}, {27, 25}}));
        pen(p, kOrange, 3.2);
        p.drawPolyline(QPolygonF({{5, 25}, {15, 21}, {21, 7}}));
        p.setPen(Qt::NoPen);
        p.setBrush(kInk);
        for (QPointF q : {QPointF(5, 25), QPointF(15, 21), QPointF(21, 7)}) p.drawEllipse(q, 2.3, 2.3);
        return true;
    }
    if (name == "quickRig") {
        // A figure with the joints it was given.
        p.setPen(Qt::NoPen);
        p.setBrush(kFill.darker(140));
        p.drawEllipse(QPointF(16, 6), 3.6, 4);
        p.drawRoundedRect(QRectF(12, 10.5, 8, 10), 2.5, 2.5);
        pen(p, kFill.darker(140), 3.4);
        p.drawPolyline(QPolygonF({{13, 12.5}, {8, 17}, {5, 22}}));
        p.drawPolyline(QPolygonF({{19, 12.5}, {24, 17}, {27, 22}}));
        p.drawLine(QPointF(14, 20), QPointF(12, 30));
        p.drawLine(QPointF(18, 20), QPointF(20, 30));
        p.setPen(Qt::NoPen);
        p.setBrush(kOrange);
        for (QPointF q : {QPointF(16, 11), QPointF(16, 19), QPointF(8, 17), QPointF(24, 17), QPointF(13, 25), QPointF(19, 25)}) p.drawEllipse(q, 1.9, 1.9);
        return true;
    }
    if (name == "baseMeshes") {
        // A head, in facets.
        p.setPen(QPen(kInk, 1.0));
        p.setBrush(kFill.darker(140));
        p.drawPolygon(QPolygonF({{16, 3}, {24, 6}, {26, 14}, {23, 23}, {19, 29}, {13, 29}, {9, 23}, {6, 14}, {8, 6}}));
        p.setBrush(kFill);
        p.drawPolygon(QPolygonF({{16, 10}, {21, 13}, {19, 21}, {13, 21}, {11, 13}}));
        for (auto [a, b] : {std::pair{QPointF(16, 3), QPointF(16, 10)}, std::pair{QPointF(26, 14), QPointF(21, 13)}, std::pair{QPointF(6, 14), QPointF(11, 13)}, std::pair{QPointF(19, 29), QPointF(19, 21)}, std::pair{QPointF(13, 29), QPointF(13, 21)}}) p.drawLine(a, b);
        return true;
    }
    if (name == "contentBrowser") {
        p.setPen(QPen(kInk, 1.1));
        p.setBrush(kFill.darker(140));
        p.drawPolygon(QPolygonF({{3, 7}, {12, 7}, {14, 10}, {29, 10}, {29, 26}, {3, 26}}));
        p.setBrush(kOrange);
        for (int k = 0; k < 3; ++k) p.drawRect(QRectF(6 + k * 7.4, 15, 5, 6));
        return true;
    }
    if (name == "centerPivot") {
        pen(p, kDim, 1.2);
        p.drawRect(QRectF(5, 5, 22, 22));
        pen(p, kOrange, 1.8);
        p.drawEllipse(QPointF(16, 16), 4, 4);
        p.drawLine(QPointF(16, 8), QPointF(16, 24));
        p.drawLine(QPointF(8, 16), QPointF(24, 16));
        return true;
    }
    if (name == "freezeTransform") {
        pen(p, kBlue, 2.0);
        for (int k = 0; k < 3; ++k) {
            const QPolygonF r = ring(12, 6, -90 + k * 60);
            p.drawLine(r[0], r[3]);
            const QPointF in = (r[0] - QPointF(16, 16)) * 0.6 + QPointF(16, 16);
            p.drawEllipse(in, 1.2, 1.2);
            p.drawEllipse(QPointF(32, 32) - in, 1.2, 1.2);
        }
        return true;
    }
    if (name == "reduce" || name == "remesh") {
        p.setPen(QPen(kInk, 1.0));
        p.setBrush(kFill.darker(150));
        p.drawRect(QRectF(4, 4, 24, 24));
        const int left = name == "reduce" ? 4 : 3, right = name == "reduce" ? 1 : 3;
        for (auto [x, n] : {std::pair{4.0, left}, std::pair{16.0, right}}) {
            const double s = 12.0 / n, h = 24.0 / (2 * n);
            for (int i = 0; i < n; ++i)
                for (int j = 0; j < 2 * n; ++j) {
                    p.drawRect(QRectF(x + i * s, 4 + j * h, s, h));
                    if (name == "remesh") p.drawLine(QPointF(x + i * s, 4 + j * h), QPointF(x + (i + 1) * s, 4 + (j + 1) * h));
                }
        }
        return true;
    }
    if (name == "flipEdge") {
        p.setPen(QPen(kInk, 1.1));
        p.setBrush(kFill.darker(150));
        p.drawPolygon(QPolygonF({{16, 3}, {28, 16}, {16, 29}, {4, 16}}));
        pen(p, kDim, 1.4);
        p.drawLine(QPointF(4, 16), QPointF(28, 16));
        pen(p, kOrange, 2.2);
        p.drawLine(QPointF(16, 3), QPointF(16, 29));
        return true;
    }
    if (name == "mergeCenter") {
        pen(p, kInk, 1.6);
        for (QPointF q : ring(13, 4, -45)) {
            const QPointF in = (q - QPointF(16, 16)) * 0.42 + QPointF(16, 16);
            p.drawLine(q, in);
            p.drawEllipse(q, 1.2, 1.2);
        }
        p.setPen(Qt::NoPen);
        p.setBrush(kOrange);
        p.drawEllipse(QPointF(16, 16), 3.6, 3.6);
        return true;
    }
    if (name == "circularize") {
        pen(p, kDim, 1.2);
        p.drawRect(QRectF(4, 4, 24, 24));
        pen(p, kOrange, 1.8);
        p.drawEllipse(QPointF(16, 16), 9, 9);
        p.setPen(Qt::NoPen);
        p.setBrush(kInk);
        for (QPointF q : ring(9, 8)) p.drawEllipse(q, 1.7, 1.7);
        return true;
    }
    if (name == "pencilCurve") {
        curve(p, kBlue);
        p.setPen(QPen(kInk, 0.8));
        p.setBrush(kOrange);
        p.drawPolygon(QPolygonF({{17, 19}, {27, 5}, {30, 8}, {20, 21}, {16, 23}}));
        return true;
    }
    if (name == "arcThree") {
        pen(p, kInk, 2.0);
        p.drawArc(QRectF(4, 7, 24, 24), 0, 180 * 16);
        p.setPen(Qt::NoPen);
        p.setBrush(kOrange);
        for (QPointF q : {QPointF(4, 19), QPointF(16, 7), QPointF(28, 19)}) p.drawRect(QRectF(q.x() - 2.4, q.y() - 2.4, 4.8, 4.8));
        return true;
    }
    if (name.startsWith("nurbs") && name.size() > 5) {
        const QString s = name.mid(5);
        const QColor f = QColor(80, 125, 175);
        QLinearGradient g(6, 4, 26, 30);
        g.setColorAt(0, f.lighter(140));
        g.setColorAt(1, f.darker(190));
        p.setBrush(g);
        p.setPen(QPen(kInk, 1.0));
        if (s == "Sphere") {
            p.drawEllipse(QRectF(4, 4, 24, 24));
            p.setBrush(Qt::NoBrush);
            p.drawEllipse(QRectF(4, 12, 24, 8));
            p.drawEllipse(QRectF(11, 4, 10, 24));
        } else if (s == "Cube") {
            const QPolygonF top({{16, 4}, {28, 10}, {16, 16}, {4, 10}}), l({{4, 10}, {16, 16}, {16, 28}, {4, 22}}), r({{16, 16}, {28, 10}, {28, 22}, {16, 28}});
            for (const QPolygonF& q : {top, l, r}) {
                p.drawPolygon(q);
                p.drawLine((q[0] + q[1]) / 2, (q[2] + q[3]) / 2);
                p.drawLine((q[1] + q[2]) / 2, (q[3] + q[0]) / 2);
            }
        } else if (s == "Cylinder" || s == "Cone") {
            const double top = s == "Cone" ? 0 : 10;
            QPainterPath b(QPointF(16 - top, 7));
            b.lineTo(6, 24);
            b.arcTo(QRectF(6, 20, 20, 8), 180, 180);
            b.lineTo(16 + top, 7);
            p.drawPath(b);
            if (top > 0) p.drawEllipse(QRectF(6, 3, 20, 8));
            p.drawLine(QPointF(16, top > 0 ? 11 : 7), QPointF(16, 28));
            p.setBrush(Qt::NoBrush);
            const double w = top > 0 ? 20 : 10;
            p.drawArc(QRectF(16 - w / 2, 12, w, 7), 180 * 16, 180 * 16);
        } else if (s == "Plane") {
            const QPolygonF q({{12, 8}, {30, 13}, {20, 25}, {2, 18}});
            p.drawPolygon(q);
            for (double t : {0.33, 0.67}) {
                p.drawLine(q[0] + (q[1] - q[0]) * t, q[3] + (q[2] - q[3]) * t);
                p.drawLine(q[0] + (q[3] - q[0]) * t, q[1] + (q[2] - q[1]) * t);
            }
        } else if (s == "Torus") {
            QPainterPath t;
            t.addEllipse(QRectF(2, 7, 28, 18));
            t.addEllipse(QRectF(11, 13, 10, 5));
            p.drawPath(t);
            for (double a : {25.0, 90.0, 155.0, 205.0, 270.0, 335.0}) {
                const double r = a * std::numbers::pi / 180;
                p.drawLine(QPointF(16 + 5 * std::cos(r), 15.5 + 2.5 * std::sin(r)), QPointF(16 + 14 * std::cos(r), 16 + 9 * std::sin(r)));
            }
        } else {
            return false;
        }
        return true;
    }
    if (name == "birail" || name == "bevelPlus" || name == "projectCurve" || name == "intersectSurfaces") {
        surface(p);
        pen(p, kOrange, 2.2);
        if (name == "birail") {
            QPainterPath a(QPointF(3, 20));
            a.quadTo(QPointF(8, 6), QPointF(18, 7));
            QPainterPath b(QPointF(16, 27));
            b.quadTo(QPointF(20, 14), QPointF(29, 12));
            p.drawPath(a);
            p.drawPath(b);
        } else if (name == "bevelPlus") {
            p.drawPolyline(QPolygonF({{3, 20}, {7, 23}, {16, 27}}));
            p.drawPolyline(QPolygonF({{3, 23.5}, {7, 26.5}, {15, 30}}));
        } else if (name == "projectCurve") {
            p.drawEllipse(QRectF(10, 11, 10, 7));
            pen(p, kInk, 1.0);
            p.drawLine(QPointF(15, 2), QPointF(15, 9));
            p.drawPolyline(QPolygonF({{13, 7}, {15, 9.5}, {17, 7}}));
        } else {
            p.drawLine(QPointF(8, 11), QPointF(23, 18));
            p.setPen(QPen(kInk, 1.0));
            p.setBrush(QColor(200, 120, 60, 120));
            p.drawPolygon(QPolygonF({{8, 3}, {23, 9}, {23, 28}, {8, 21}}));
        }
        return true;
    }
    if (name == "smoothTarget" || name == "cloneTarget" || name == "maskTarget" || name == "eraseTarget") {
        const QColor c = name == "smoothTarget" ? kBlue : name == "cloneTarget" ? kGreen : name == "maskTarget" ? kInk : kRed;
        pen(p, kDim, 1.3);
        for (double r : {11.0, 6.5}) p.drawEllipse(QPointF(12.5, 19), r, r);
        pen(p, kInk, 2.4);
        p.drawLine(QPointF(27, 4), QPointF(16, 16));
        p.setPen(Qt::NoPen);
        p.setBrush(c);
        p.drawEllipse(QPointF(13, 19), 4, 4);
        return true;
    }
    if (name == "convertFrozen") {
        quads(p, kFill.darker(160), kBlue);
        pen(p, Qt::white, 1.4);
        for (int k = 0; k < 3; ++k) {
            const QPolygonF r = ring(5.5, 6, k * 60, {22.5, 16});
            p.drawLine(r[0], r[3]);
        }
        return true;
    }
    if (name == "cloth") {
        cloth(p, kFill);
        return true;
    }
    if (name == "cache") {
        cylinder(p, kFill.darker(150));
        mark(p, '+');
        return true;
    }
    if (name == "emitter") {
        p.setPen(Qt::NoPen);
        p.setBrush(kOrange);
        p.drawEllipse(QPointF(16, 26), 3.5, 3.5);
        p.setBrush(kInk);
        for (int ring_of = 0; ring_of < 3; ++ring_of)
            for (int k = -2; k <= 2; ++k) {
                const double a = (-90 + k * (26 - ring_of * 3)) * std::numbers::pi / 180.0, r = 8 + ring_of * 6;
                p.drawEllipse(QPointF(16 + r * std::cos(a), 26 + r * std::sin(a)), 1.5, 1.5);
            }
        return true;
    }
    if (name == "collider") {
        // A ball stopped by a surface.
        p.setPen(QPen(kInk, 1.1));
        p.setBrush(kFill);
        p.drawPolygon(QPolygonF({{2, 24}, {10, 18}, {30, 18}, {22, 24}}));
        p.setBrush(kOrange);
        p.drawEllipse(QPointF(16, 13), 6.5, 6.5);
        pen(p, kInk, 1.4);
        p.drawLine(QPointF(16, 1), QPointF(16, 4));
        return true;
    }
    if (name == "playDyn") {
        pen(p, kInk, 1.6);
        p.drawEllipse(QRectF(4, 4, 24, 24));
        p.setPen(Qt::NoPen);
        p.setBrush(kGreen);
        p.drawPolygon(QPolygonF({{12, 9}, {24, 16}, {12, 23}}));
        return true;
    }
    if (name == "rigid" || name == "rigidPassive") {
        // A box: falling when active, on the ground when passive.
        const bool active = name == "rigid";
        p.save();
        p.translate(16, active ? 19 : 17);
        if (active) p.rotate(22);
        p.setPen(QPen(kInk, 1.2));
        p.setBrush(active ? kOrange : kFill);
        p.drawRect(QRectF(-7, -7, 14, 14));
        p.restore();
        pen(p, active ? kOrange : kInk, active ? 1.5 : 2.2);
        if (active) {
            for (double x : {8.0, 16.0, 24.0}) p.drawLine(QPointF(x, 2), QPointF(x, 7));
        } else {
            p.drawLine(QPointF(3, 25.5), QPointF(29, 25.5));
        }
        return true;
    }
    if (name == "gravity") {
        pen(p, kInk, 2.0);
        p.drawLine(QPointF(16, 3), QPointF(16, 21));
        p.drawPolyline(QPolygonF({{10, 15}, {16, 22}, {22, 15}}));
        pen(p, kOrange, 2.2);
        p.drawLine(QPointF(5, 28), QPointF(27, 28));
        return true;
    }
    if (name == "turbulence") {
        pen(p, kInk, 1.8);
        for (int k = 0; k < 3; ++k) {
            const double y = 8 + k * 8;
            QPainterPath s(QPointF(3, y));
            s.cubicTo(QPointF(8, y - 8), QPointF(11, y + 8), QPointF(16, y));
            s.cubicTo(QPointF(21, y - 8), QPointF(24, y + 8), QPointF(29, y));
            p.drawPath(s);
        }
        return true;
    }
    if (name == "air") {
        pen(p, kInk, 1.8);
        for (int k = 0; k < 3; ++k) {
            const double y = 9 + k * 7, end = k == 1 ? 25 : 20;
            QPainterPath s(QPointF(3, y));
            s.lineTo(end, y);
            s.arcTo(QRectF(end - 3, y - 6, 6, 6), 270, 220);
            p.drawPath(s);
        }
        return true;
    }
    if (name.startsWith("uvCyl") || name.startsWith("uvSph") || name == "uvContour" || name == "uvAutoSeam" || name == "uvDelete" || name == "uvGrab" || name == "uvCutSew") {
        // A checkered square, as the other UV icons have, with what is done to it.
        for (int i = 0; i < 4; ++i)
            for (int j = 0; j < 4; ++j) p.fillRect(QRectF(5 + i * 5.5, 5 + j * 5.5, 5.5, 5.5), (i + j) % 2 ? QColor(95, 100, 110) : QColor(170, 175, 185));
        pen(p, kOrange, 1.8);
        if (name == "uvCylindrical") {
            p.drawEllipse(QRectF(6, 4, 20, 7));
            p.drawArc(QRectF(6, 20, 20, 7), 180 * 16, 180 * 16);
            p.drawLine(QPointF(6, 7.5), QPointF(6, 23.5));
            p.drawLine(QPointF(26, 7.5), QPointF(26, 23.5));
        } else if (name == "uvSpherical") {
            p.drawEllipse(QRectF(5, 5, 22, 22));
            p.drawEllipse(QRectF(5, 12, 22, 8));
        } else if (name == "uvContour") {
            QPainterPath s(QPointF(4, 10));
            s.quadTo(QPointF(16, 2), QPointF(28, 10));
            s.lineTo(26, 26);
            s.quadTo(QPointF(16, 18), QPointF(6, 26));
            s.closeSubpath();
            p.drawPath(s);
        } else if (name == "uvAutoSeam") {
            p.drawPolyline(QPolygonF({{5, 10}, {13, 14}, {16, 24}, {27, 22}}));
            mark(p, 'k');
        } else if (name == "uvDelete") {
            mark(p, 'x');
        } else if (name == "uvGrab") {
            mark(p, 'e');
        } else {
            mark(p, '/');
        }
        return true;
    }
    if (name == "ghost" || name == "unghost" || name == "ghostEditor") {
        for (int k = 0; k < 3; ++k) {
            QColor c = kInk;
            c.setAlpha(name == "unghost" && k < 2 ? 40 : 70 + k * 90);
            p.setPen(Qt::NoPen);
            p.setBrush(c);
            const double x = 3 + k * 7;
            p.drawEllipse(QPointF(x + 5, 8), 3.4, 3.4);
            p.drawRoundedRect(QRectF(x + 1.5, 12, 7, 15), 3, 3);
        }
        if (name != "ghost") mark(p, name == "unghost" ? 'x' : '#');
        return true;
    }
    if (name == "bakeAnimation" || name == "keyAnimated") {
        pen(p, kInk, 1.6);
        QPainterPath s(QPointF(3, 24));
        s.cubicTo(QPointF(11, 0), QPointF(20, 32), QPointF(29, 7));
        p.drawPath(s);
        p.setPen(Qt::NoPen);
        p.setBrush(kRed);
        const int n = name == "bakeAnimation" ? 9 : 3;
        for (int i = 0; i < n; ++i) {
            const QPointF q = s.pointAtPercent(double(i) / (n - 1));
            p.drawPolygon(ring(n > 3 ? 2.2 : 3.4, 4, -90, q));
        }
        return true;
    }
    if (name == "poleVector") {
        pen(p, kInk, 2.0);
        p.drawPolyline(QPolygonF({{6, 5}, {14, 16}, {6, 27}}));
        pen(p, kOrange, 1.8);
        p.drawLine(QPointF(15, 16), QPointF(25, 16));
        p.drawPolyline(QPolygonF({{22, 13}, {25.5, 16}, {22, 19}}));
        p.setPen(Qt::NoPen);
        p.setBrush(kBlue);
        for (QPointF q : {QPointF(6, 5), QPointF(14, 16), QPointF(6, 27)}) p.drawEllipse(q, 2.6, 2.6);
        return true;
    }
    if (name == "lattice") {
        pen(p, kDim, 1.0);
        for (int i = 0; i < 4; ++i) {
            p.drawLine(QPointF(5 + i * 7.3, 5), QPointF(5 + i * 7.3, 27));
            p.drawLine(QPointF(5, 5 + i * 7.3), QPointF(27, 5 + i * 7.3));
        }
        p.setPen(Qt::NoPen);
        p.setBrush(kOrange);
        for (int i = 0; i < 4; ++i)
            for (int j = 0; j < 4; ++j) p.drawEllipse(QPointF(5 + i * 7.3, 5 + j * 7.3), 1.7, 1.7);
        return true;
    }
    if (name.startsWith("mat") && name.size() > 3) {
        // A material's ball by its kind: its highlight, bands or shading.
        const QString s = name.mid(3);
        const QColor base = s == "OpenPbr" ? QColor(190, 150, 90) : s == "Lambert" ? QColor(140, 145, 155) : s == "Anisotropic" ? QColor(150, 110, 160) : s == "Blinn" ? QColor(90, 140, 190) : s == "Phong" ? QColor(100, 165, 120)
                          : s == "PhongE" ? QColor(180, 110, 90) : QColor(120, 130, 145);
        const QRectF r(4, 4, 24, 24);
        QRadialGradient g(QPointF(12, 11), 18);
        g.setColorAt(0, base.lighter(120));
        g.setColorAt(1, base.darker(260));
        p.setPen(Qt::NoPen);
        p.setBrush(g);
        if (s == "UseBackground") {
            p.setBrush(QColor(70, 90, 115));
            p.drawRect(QRectF(3, 5, 26, 22));
            p.setBrush(QColor(20, 24, 30, 170));
            p.drawEllipse(QRectF(6, 18, 20, 7));
            p.setPen(QPen(kInk, 1.2, Qt::DashLine));
            p.setBrush(Qt::NoBrush);
            p.drawEllipse(QRectF(9, 7, 14, 14));
            return true;
        }
        if (s == "Surface") {
            p.setBrush(QColor(230, 215, 150));
            p.drawEllipse(r);
            return true;
        }
        p.drawEllipse(r);
        QPainterPath ball;
        ball.addEllipse(r);
        p.save();
        p.setClipPath(ball);
        if (s == "Layered") {
            p.fillRect(QRectF(4, 4, 24, 8), QColor(90, 150, 200, 190));
            p.fillRect(QRectF(4, 12, 24, 8), QColor(220, 150, 70, 190));
            p.fillRect(QRectF(4, 20, 24, 8), QColor(110, 180, 110, 190));
        } else if (s == "Ramp") {
            QLinearGradient l(4, 4, 28, 28);
            l.setColorAt(0, QColor(250, 230, 120));
            l.setColorAt(0.5, QColor(210, 80, 90));
            l.setColorAt(1, QColor(50, 40, 110));
            p.fillRect(r, l);
        } else if (s == "ShadingMap") {
            for (auto [y, c] : {std::pair{4.0, QColor(235, 225, 200)}, std::pair{12.0, QColor(170, 120, 90)}, std::pair{21.0, QColor(80, 55, 60)}}) p.fillRect(QRectF(4, y, 24, 9), c);
        } else if (s == "Anisotropic") {
            p.setBrush(QColor(255, 255, 255, 170));
            p.translate(12, 12);
            p.rotate(-35);
            p.drawEllipse(QPointF(0, 0), 8, 2);
        } else if (s != "Lambert") {
            const double w = s == "Phong" ? 2.4 : s == "PhongE" ? 4.6 : s == "OpenPbr" ? 3.0 : 3.6;
            QRadialGradient h(QPointF(12, 11), w * 1.5);
            h.setColorAt(0, QColor(255, 255, 255, 240));
            h.setColorAt(1, QColor(255, 255, 255, 0));
            p.setBrush(h);
            p.drawEllipse(QPointF(12, 11), w * 1.5, w * 1.5);
        }
        p.restore();
        return true;
    }
    return false;
}

} // namespace az
