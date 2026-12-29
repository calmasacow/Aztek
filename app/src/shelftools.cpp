#include "shelftools.h"

#include "editors.h"
#include "examples.h"
#include "fileoptions.h"
#include "host.h"
#include "mainwindow.h"
extern "C" {
#include "aztek.h"
}

#include <QCheckBox>
#include <QColorDialog>
#include <QComboBox>
#include <QCoreApplication>
#include <QDir>
#include <QDirIterator>
#include <QDoubleSpinBox>
#include <QFile>
#include <QFileDialog>
#include <QFileInfo>
#include <QFontComboBox>
#include <QFormLayout>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QImage>
#include <QJsonArray>
#include <QLabel>
#include <QLineEdit>
#include <QListWidget>
#include <QMenu>
#include <QPainter>
#include <QPainterPath>
#include <QPlainTextEdit>
#include <QPointer>
#include <QProcess>
#include <QPushButton>
#include <QRegularExpression>
#include <QSlider>
#include <QSpinBox>
#include <QSplitter>
#include <QStandardPaths>
#include <QTableWidget>
#include <QTemporaryDir>
#include <QTimer>
#include <QTransform>
#include <QTreeWidget>
#include <QVBoxLayout>
#include <QXmlStreamReader>
#include <algorithm>
#include <cmath>
#include <memory>
#include <numbers>

namespace az {

namespace {

QWidget* shell(QWidget* parent, const QString& title, int w, int h) {
    auto* win = new QWidget(parent, editor_window_flags());
    win->setWindowTitle(title);
    win->resize(w, h);
    return win;
}

void keep_up(QWidget* w, std::function<void()> fn) {
    QObject::connect(Host::get(), &Host::sceneChanged, w, [w, fn] {
        if (w->isVisible()) fn();
    });
}

// ---------------------------------------------------------------------------------------------------------------------
// Outlines: a path's closed loops as polyOutline takes them, Y up.

QJsonArray loops_of(const QPainterPath& path, double scale, QPointF origin, int steps) {
    QJsonArray loops, loop;
    QPointF at;
    auto add = [&](QPointF p) {
        loop.append((p.x() - origin.x()) * scale);
        loop.append((origin.y() - p.y()) * scale);
        at = p;
    };
    auto close = [&] {
        if (loop.size() >= 6) loops.append(loop);
        loop = QJsonArray();
    };
    for (int i = 0; i < path.elementCount(); ++i) {
        const QPainterPath::Element e = path.elementAt(i);
        if (e.type == QPainterPath::MoveToElement) {
            close();
            add(e);
        } else if (e.type == QPainterPath::LineToElement) {
            add(e);
        } else if (e.type == QPainterPath::CurveToElement && i + 2 < path.elementCount()) {
            const QPointF a = at, b = e, c = path.elementAt(i + 1), d = path.elementAt(i + 2);
            for (int k = 1; k <= steps; ++k) {
                const double t = double(k) / steps, u = 1.0 - t;
                add(u * u * u * a + 3 * u * u * t * b + 3 * u * t * t * c + t * t * t * d);
            }
            i += 2;
        }
    }
    close();
    return loops;
}

// A path's loops that bound what is filled: by the winding rule a loop inside another that turns the same way is no hole.
// Curves stay curves, which QPainterPath::simplified would make into short lines.
QPainterPath filled_loops(const QPainterPath& path, bool even_odd) {
    QList<QPainterPath> parts;
    for (int i = 0; i < path.elementCount(); ++i) {
        const QPainterPath::Element e = path.elementAt(i);
        if (e.type == QPainterPath::MoveToElement) parts.append(QPainterPath(e));
        else if (e.type == QPainterPath::LineToElement) parts.last().lineTo(e);
        else if (e.type == QPainterPath::CurveToElement && i + 2 < path.elementCount()) {
            parts.last().cubicTo(e, path.elementAt(i + 1), path.elementAt(i + 2));
            i += 2;
        }
    }
    QList<QPolygonF> shape;
    QList<int> turn;
    for (const QPainterPath& p : parts) {
        const QPolygonF q = p.toFillPolygon(QTransform::fromScale(16, 16));
        double area = 0;
        for (int i = 0; i + 1 < q.size(); ++i) area += q[i].x() * q[i + 1].y() - q[i + 1].x() * q[i].y();
        shape << q;
        turn << (area > 0 ? 1 : area < 0 ? -1 : 0);
    }
    QPainterPath out;
    for (int i = 0; i < parts.size(); ++i) {
        if (!turn[i]) continue;
        int outside = 0;
        for (int j = 0; j < parts.size(); ++j)
            if (j != i && turn[j] && shape[j].containsPoint(shape[i].first(), Qt::OddEvenFill)) outside += turn[j];
        if (!even_odd && (outside == 0) == (outside + turn[i] == 0)) continue;
        parts[i].closeSubpath();
        out.addPath(parts[i]);
    }
    out.setFillRule(Qt::OddEvenFill);
    return out;
}

void make_outline_mesh(const QJsonArray& loops, double depth, const QString& name) {
    if (loops.isEmpty()) {
        log("// Warning: there is no closed outline to make a mesh from //", 4);
        return;
    }
    exec("polyOutline", QJsonObject{{"loops", loops}, {"depth", depth}, {"name", name}});
}

QWidget* type_window(QWidget* parent) {
    auto* win = shell(parent, "Type", 340, 320);
    win->setObjectName("typeMesh");
    auto* v = new QVBoxLayout(win);
    auto* text = new QPlainTextEdit("3D Type", win);
    text->setMaximumHeight(90);
    v->addWidget(text);
    auto* form = new QFormLayout();
    auto* font = new QFontComboBox(win);
    font->setFontFilters(QFontComboBox::ScalableFonts);
    form->addRow("Font:", font);
    auto* style = new QHBoxLayout();
    auto* bold = new QCheckBox("Bold", win);
    auto* italic = new QCheckBox("Italic", win);
    style->addWidget(bold);
    style->addWidget(italic);
    style->addStretch(1);
    form->addRow("Style:", style);
    auto* align = new QComboBox(win);
    align->addItems({"Left", "Centre", "Right"});
    form->addRow("Alignment:", align);
    auto number = [win, form](const QString& label, double lo, double hi, double value) {
        auto* s = new QDoubleSpinBox(win);
        s->setRange(lo, hi);
        s->setDecimals(3);
        s->setValue(value);
        form->addRow(label, s);
        return s;
    };
    auto* size = number("Font Size:", 0.001, 10000, 10);
    auto* depth = number("Extrude Distance:", 0, 10000, 1.8);
    auto* steps = new QSpinBox(win);
    steps->setRange(1, 32);
    steps->setValue(4);
    form->addRow("Curve Resolution:", steps);
    v->addLayout(form);
    v->addStretch(1);
    auto* row = new QHBoxLayout();
    row->addStretch(1);
    auto* go = new QPushButton("Create", win);
    auto* shut = new QPushButton("Close", win);
    row->addWidget(go);
    row->addWidget(shut);
    v->addLayout(row);
    QObject::connect(shut, &QPushButton::clicked, win, &QWidget::close);
    QObject::connect(go, &QPushButton::clicked, win, [=] {
        // Drawn large, so the font's hinting doesn't show, and scaled to the size asked for.
        QFont f = font->currentFont();
        f.setPixelSize(400);
        f.setBold(bold->isChecked());
        f.setItalic(italic->isChecked());
        f.setHintingPreference(QFont::PreferNoHinting);
        const QFontMetricsF fm(f);
        QPainterPath path;
        double y = 0;
        for (const QString& line : text->toPlainText().split('\n')) {
            const double w = fm.horizontalAdvance(line);
            path.addText(QPointF(align->currentIndex() == 0 ? 0 : align->currentIndex() == 1 ? -w / 2 : -w, y), f, line);
            y += fm.lineSpacing();
        }
        make_outline_mesh(loops_of(filled_loops(path, false), size->value() / 400.0, QPointF(), steps->value()), depth->value(), "typeMesh1");
    });
    return win;
}

// ---------------------------------------------------------------------------------------------------------------------
// SVG: the filled shapes of a file. Paths, rectangles, circles, ellipses and polygons, with their groups' transforms.

QList<double> numbers(const QString& s) {
    static const QRegularExpression re("[+-]?(?:\\d+\\.?\\d*|\\.\\d+)(?:[eE][+-]?\\d+)?");
    QList<double> out;
    for (auto it = re.globalMatch(s); it.hasNext();) out << it.next().captured().toDouble();
    return out;
}

QTransform svg_transform(const QString& s) {
    static const QRegularExpression re("(\\w+)\\s*\\(([^)]*)\\)");
    QTransform out;
    for (auto it = re.globalMatch(s); it.hasNext();) {
        const auto m = it.next();
        const QString kind = m.captured(1);
        QList<double> n = numbers(m.captured(2));
        if (n.isEmpty()) continue;
        QTransform t;
        if (kind == "matrix" && n.size() >= 6) t = QTransform(n[0], n[1], n[2], n[3], n[4], n[5]);
        else if (kind == "translate") t.translate(n[0], n.value(1, 0));
        else if (kind == "scale") t.scale(n[0], n.value(1, n[0]));
        else if (kind == "rotate") {
            t.translate(n.value(1, 0), n.value(2, 0));
            t.rotate(n[0]);
            t.translate(-n.value(1, 0), -n.value(2, 0));
        } else if (kind == "skewX") t.shear(std::tan(n[0] * std::numbers::pi / 180.0), 0);
        else if (kind == "skewY") t.shear(0, std::tan(n[0] * std::numbers::pi / 180.0));
        out = t * out;
    }
    return out;
}

// An elliptical arc from the path's end, by the SVG specification's endpoint to centre form.
void svg_arc(QPainterPath& p, double rx, double ry, double turn, bool large, bool sweep, QPointF to) {
    const QPointF from = p.currentPosition();
    rx = std::abs(rx);
    ry = std::abs(ry);
    if (rx == 0 || ry == 0 || from == to) {
        p.lineTo(to);
        return;
    }
    const double phi = turn * std::numbers::pi / 180.0, c = std::cos(phi), s = std::sin(phi);
    const QPointF d = (from - to) / 2;
    const double x = c * d.x() + s * d.y(), y = -s * d.x() + c * d.y();
    const double over = x * x / (rx * rx) + y * y / (ry * ry);
    if (over > 1) {
        rx *= std::sqrt(over);
        ry *= std::sqrt(over);
    }
    const double below = rx * rx * y * y + ry * ry * x * x;
    double k = std::sqrt(std::max(0.0, (rx * rx * ry * ry - below) / below));
    if (large == sweep) k = -k;
    const double cx = k * rx * y / ry, cy = -k * ry * x / rx;
    const QPointF mid = (from + to) / 2 + QPointF(c * cx - s * cy, s * cx + c * cy);
    const double a0 = std::atan2((y - cy) / ry, (x - cx) / rx), a1 = std::atan2((-y - cy) / ry, (-x - cx) / rx);
    double sweep_by = a1 - a0;
    if (sweep && sweep_by < 0) sweep_by += 2 * std::numbers::pi;
    if (!sweep && sweep_by > 0) sweep_by -= 2 * std::numbers::pi;
    const int parts = std::max(1, int(std::ceil(std::abs(sweep_by) / (std::numbers::pi / 2) - 1e-9)));
    const double step = sweep_by / parts, h = 4.0 / 3.0 * std::tan(step / 4);
    auto at = [&](double u, double w) { return mid + QPointF(c * rx * u - s * ry * w, s * rx * u + c * ry * w); };
    for (int i = 0; i < parts; ++i) {
        const double a = a0 + i * step, b = a + step;
        p.cubicTo(at(std::cos(a) - h * std::sin(a), std::sin(a) + h * std::cos(a)), at(std::cos(b) + h * std::sin(b), std::sin(b) - h * std::cos(b)),
                  i + 1 == parts ? to : at(std::cos(b), std::sin(b)));
    }
}

QPainterPath svg_path(const QString& d) {
    QPainterPath p;
    int i = 0;
    const int n = d.size();
    auto skip = [&] {
        while (i < n && (d[i].isSpace() || d[i] == ',')) ++i;
    };
    static const QRegularExpression re("[+-]?(?:\\d+\\.?\\d*|\\.\\d+)(?:[eE][+-]?\\d+)?");
    bool ok = true;
    auto num = [&]() -> double {
        skip();
        const auto m = re.match(d, i, QRegularExpression::NormalMatch, QRegularExpression::AnchorAtOffsetMatchOption);
        if (!m.hasMatch()) {
            ok = false;
            return 0;
        }
        i += m.capturedLength();
        return m.captured().toDouble();
    };
    // An arc's flags are one digit each, and may have nothing between them and the next number.
    auto flag = [&]() -> bool {
        skip();
        if (i >= n || (d[i] != '0' && d[i] != '1')) {
            ok = false;
            return false;
        }
        return d[i++] == '1';
    };
    QChar cmd, last;
    QPointF control, start;
    while (ok) {
        skip();
        if (i >= n) break;
        if (d[i].isLetter()) cmd = d[i++];
        else if (cmd.isNull() || cmd.toUpper() == 'Z') break;
        const bool rel = cmd.isLower();
        const QPointF at = p.currentPosition();
        auto point = [&] {
            const double x = num(), y = num();
            return rel ? at + QPointF(x, y) : QPointF(x, y);
        };
        const char up = cmd.toUpper().toLatin1();
        const char before = last.toUpper().toLatin1();
        QPointF c = at;
        if (up == 'Z') {
            p.closeSubpath();
            p.moveTo(start);
        } else if (up == 'M') {
            const QPointF q = point();
            if (!ok) break;
            p.moveTo(q);
            start = q;
            // More pairs after a move are lines.
            cmd = rel ? 'l' : 'L';
        } else if (up == 'L') {
            const QPointF q = point();
            if (ok) p.lineTo(q);
        } else if (up == 'H' || up == 'V') {
            const double x = num();
            if (ok) p.lineTo(up == 'H' ? QPointF(rel ? at.x() + x : x, at.y()) : QPointF(at.x(), rel ? at.y() + x : x));
        } else if (up == 'C' || up == 'S') {
            const QPointF a = up == 'C' ? point() : before == 'C' || before == 'S' ? 2 * at - control : at;
            const QPointF b = point(), q = point();
            if (ok) p.cubicTo(a, b, q);
            c = b;
        } else if (up == 'Q' || up == 'T') {
            const QPointF a = up == 'Q' ? point() : before == 'Q' || before == 'T' ? 2 * at - control : at;
            const QPointF q = point();
            if (ok) p.quadTo(a, q);
            c = a;
        } else if (up == 'A') {
            const double rx = num(), ry = num(), turn = num();
            const bool large = flag(), sweep = flag();
            const QPointF q = point();
            if (ok) svg_arc(p, rx, ry, turn, large, sweep, q);
        } else {
            break;
        }
        control = c;
        last = QChar(up);
    }
    return p;
}

// Every filled shape in the file as one path. Shapes that overlap are joined.
QPainterPath read_svg(QIODevice* file, QString* error) {
    QXmlStreamReader x(file);
    QPainterPath out;
    struct Level { QTransform t; bool filled, even; };
    QList<Level> levels{{QTransform(), true, false}};
    static const QStringList kNotDrawn{"defs", "clipPath", "mask", "symbol", "pattern", "marker", "metadata", "style", "title", "desc"};
    while (!x.atEnd()) {
        x.readNext();
        if (x.isEndElement() && levels.size() > 1) levels.removeLast();
        if (!x.isStartElement()) continue;
        const QString name = x.name().toString();
        if (kNotDrawn.contains(name)) {
            x.skipCurrentElement();
            continue;
        }
        const QXmlStreamAttributes a = x.attributes();
        auto style = [&a](const QString& key) {
            for (const QString& part : a.value("style").toString().split(';'))
                if (part.section(':', 0, 0).trimmed() == key) return part.section(':', 1).trimmed();
            return a.value(key).toString();
        };
        auto num = [&a](const char* key) { return numbers(a.value(QString(key)).toString()).value(0, 0.0); };
        Level l = levels.last();
        l.t = svg_transform(a.value("transform").toString()) * l.t;
        const QString fill = style("fill"), rule = style("fill-rule");
        if (!fill.isEmpty()) l.filled = fill != "none";
        if (!rule.isEmpty()) l.even = rule == "evenodd";
        levels << l;
        QPainterPath p;
        if (name == "path") p = svg_path(a.value("d").toString());
        else if (name == "rect") {
            const QRectF r(num("x"), num("y"), num("width"), num("height"));
            const double rx = a.hasAttribute("rx") ? num("rx") : num("ry"), ry = a.hasAttribute("ry") ? num("ry") : rx;
            if (rx > 0 && ry > 0) p.addRoundedRect(r, rx, ry);
            else p.addRect(r);
        } else if (name == "circle") p.addEllipse(QPointF(num("cx"), num("cy")), num("r"), num("r"));
        else if (name == "ellipse") p.addEllipse(QPointF(num("cx"), num("cy")), num("rx"), num("ry"));
        else if (name == "polygon" || name == "polyline") {
            const QList<double> n = numbers(a.value("points").toString());
            QPolygonF poly;
            for (int i = 0; i + 1 < n.size(); i += 2) poly << QPointF(n[i], n[i + 1]);
            p.addPolygon(poly);
            p.closeSubpath();
        }
        if (p.isEmpty() || !l.filled || style("display") == "none") continue;
        out = out.united(l.t.map(filled_loops(p, l.even)));
    }
    if (x.hasError()) *error = x.errorString();
    return out;
}

// ---------------------------------------------------------------------------------------------------------------------
// The Motion Trail Editor: the scene's trails, with their frames.

QWidget* motion_trail_editor(QWidget* parent) {
    auto* win = shell(parent, "Motion Trail Editor", 480, 260);
    win->setObjectName("motionTrailEditor");
    auto* v = new QVBoxLayout(win);
    auto* table = new QTableWidget(0, 4, win);
    table->setHorizontalHeaderLabels({"Motion Trail", "Start Time", "End Time", "Increment"});
    table->horizontalHeader()->setSectionResizeMode(0, QHeaderView::Stretch);
    table->verticalHeader()->hide();
    table->setSelectionBehavior(QAbstractItemView::SelectRows);
    v->addWidget(table, 1);
    auto fill = [table] {
        const QJsonArray trails = ask("ls", QJsonObject{{"type", "motionTrail"}}).toArray();
        QSignalBlocker block(table);
        if (table->findChild<QLineEdit*>()) return; // a cell is being typed in
        table->setRowCount(trails.size());
        for (int r = 0; r < trails.size(); ++r) {
            const QString node = trails[r].toString();
            QStringList cells{node};
            for (const char* at : {".startTime", ".endTime", ".increment"}) cells << QString::number(ask("getAttr", QJsonObject{{"args", QJsonArray{node + at}}}).toDouble());
            for (int c = 0; c < 4; ++c) {
                if (table->item(r, c) && table->item(r, c)->text() == cells[c]) continue;
                auto* it = new QTableWidgetItem(cells[c]);
                if (c == 0) it->setFlags(it->flags() & ~Qt::ItemIsEditable);
                table->setItem(r, c, it);
            }
        }
    };
    auto picked = [table] {
        QStringList out;
        for (const QModelIndex& i : table->selectionModel()->selectedRows()) out << table->item(i.row(), 0)->text();
        return out;
    };
    // A trail's handle: the object its points are drawn under.
    auto handle = [](const QString& node) {
        const QString shape = ask("listConnections", QJsonObject{{"args", QJsonArray{node + ".points"}}, {"shapes", true}}).toArray().at(0).toString();
        return ask("listRelatives", QJsonObject{{"args", QJsonArray{shape}}, {"parent", true}}).toArray().at(0).toString();
    };
    QObject::connect(table, &QTableWidget::itemChanged, win, [table, fill](QTableWidgetItem* it) {
        bool ok = false;
        const double x = it->text().toDouble(&ok);
        static const char* const kFlags[] = {"", "startTime", "endTime", "increment"};
        if (ok && it->column() > 0) exec("snapshot", QJsonObject{{"args", QJsonArray{table->item(it->row(), 0)->text()}}, {"edit", true}, {kFlags[it->column()], x}});
        fill();
    });
    auto* row = new QHBoxLayout();
    auto button = [win, row](const QString& label, std::function<void()> fn) {
        auto* b = new QPushButton(label, win);
        QObject::connect(b, &QPushButton::clicked, win, fn);
        row->addWidget(b);
    };
    button("Create", [fill] {
        exec("snapshot", QJsonObject{{"motionTrail", true}});
        fill();
    });
    button("Select", [picked, handle] {
        QJsonArray names;
        for (const QString& n : picked()) names.append(handle(n));
        if (!names.isEmpty()) exec("select", QJsonObject{{"args", names}, {"replace", true}});
    });
    button("Show/Hide", [picked, handle] {
        for (const QString& n : picked()) {
            const QString plug = handle(n) + ".visibility";
            exec("setAttr", QJsonObject{{"args", QJsonArray{plug, !ask("getAttr", QJsonObject{{"args", QJsonArray{plug}}}).toBool()}}});
        }
    });
    button("Delete", [picked, handle, fill] {
        QJsonArray names;
        for (const QString& n : picked()) names << handle(n) << n;
        if (!names.isEmpty()) exec("delete", QJsonObject{{"args", names}});
        fill();
    });
    row->addStretch(1);
    v->addLayout(row);
    fill();
    keep_up(win, fill);
    return win;
}

// ---------------------------------------------------------------------------------------------------------------------
// The Ghosting Editor: the ghosting command's options, on the ghosted objects as they change.

QWidget* ghost_editor(QWidget* parent) {
    auto* win = shell(parent, "Ghosting Editor", 340, 420);
    win->setObjectName("ghostEditor");
    auto* v = new QVBoxLayout(win);
    auto* form = new QFormLayout();
    auto get = [](const char* flag) { return ask("ghosting", QJsonObject{{"query", true}, {"queried", QJsonArray{flag}}}); };
    // Each change goes to the defaults and to everything ghosted.
    auto set = [](const char* flag, const QJsonValue& x) {
        QJsonObject c{{"edit", true}, {"allGhostedObjects", true}};
        c[flag] = x;
        exec("ghosting", c);
    };
    auto* mode = new QComboBox(win);
    for (auto [label, id] : {std::pair{"Pre and Post Frames", "preAndPost"}, std::pair{"Pre Frames", "pre"}, std::pair{"Post Frames", "post"}, std::pair{"Custom Frames", "custom"}, std::pair{"Keyframes", "keyframes"}})
        mode->addItem(label, id);
    mode->setCurrentIndex(std::max(0, mode->findData(get("mode").toString())));
    form->addRow("Ghosting Mode:", mode);
    auto* custom = new QLineEdit(win);
    {
        QStringList l;
        for (const QJsonValue& x : get("customFrames").toArray()) l << QString::number(x.toDouble());
        custom->setText(l.join(' '));
    }
    form->addRow("Custom Frames:", custom);
    auto count = [&](const char* label, const char* flag, int lo, int fallback) {
        auto* s = new QSpinBox(win);
        s->setRange(lo, 1000);
        const QJsonValue x = get(flag);
        s->setValue(x.isDouble() ? x.toInt() : fallback);
        QObject::connect(s, &QSpinBox::valueChanged, win, [set, flag](int n) { set(flag, n); });
        form->addRow(label, s);
        return s;
    };
    auto* pre = count("Pre Frames:", "preFrames", 0, 3);
    auto* post = count("Post Frames:", "postFrames", 0, 3);
    count("Step:", "ghostsStep", 1, 1);
    auto opacity = [&](const char* label, const char* flag, double fallback) {
        auto* s = new QDoubleSpinBox(win);
        s->setRange(0, 1);
        s->setSingleStep(0.05);
        const QJsonValue x = get(flag);
        s->setValue(x.isDouble() ? x.toDouble() : fallback);
        QObject::connect(s, &QDoubleSpinBox::valueChanged, win, [set, flag](double n) { set(flag, n); });
        form->addRow(label, s);
    };
    opacity("Near Opacity:", "nearOpacity", 0.5);
    opacity("Far Opacity:", "farOpacity", 0.1);
    auto colour = [&](const char* label, const char* flag) {
        auto* b = new QPushButton(win);
        const QJsonArray x = get(flag).toArray();
        auto shown = std::make_shared<QColor>(QColor::fromRgbF(x.at(0).toDouble(), x.at(1).toDouble(), x.at(2).toDouble()));
        auto paint = [b, shown] {
            QPixmap p(48, 14);
            p.fill(*shown);
            b->setIcon(QIcon(p));
            b->setIconSize(p.size());
        };
        paint();
        QObject::connect(b, &QPushButton::clicked, win, [win, set, flag, shown, paint] {
            const QColor c = QColorDialog::getColor(*shown, win, "Ghost Colour");
            if (!c.isValid()) return;
            *shown = c;
            paint();
            set(flag, QJsonArray{c.redF(), c.greenF(), c.blueF()});
        });
        form->addRow(label, b);
    };
    colour("Pre Colour:", "preColor");
    colour("Post Colour:", "postColor");
    v->addLayout(form);
    auto follow = [mode, custom, pre, post] {
        const QString m = mode->currentData().toString();
        custom->setEnabled(m == "custom");
        pre->setEnabled(m == "preAndPost" || m == "pre");
        post->setEnabled(m == "preAndPost" || m == "post");
    };
    follow();
    QObject::connect(mode, &QComboBox::currentIndexChanged, win, [set, mode, follow] {
        set("mode", mode->currentData().toString());
        follow();
    });
    QObject::connect(custom, &QLineEdit::editingFinished, win, [set, custom] {
        QJsonArray l;
        for (double x : numbers(custom->text())) l.append(x);
        set("customFrames", l.isEmpty() ? QJsonValue(QJsonArray{-9999999}) : QJsonValue(l));
    });
    auto* list = new QLabel(win);
    list->setWordWrap(true);
    v->addWidget(list);
    v->addStretch(1);
    auto refresh = [list, get] {
        QStringList names;
        for (const QJsonValue& x : get("ghostedObjects").toArray()) names << x.toString().section('|', -1);
        list->setText("Ghosted: " + (names.isEmpty() ? QString("nothing") : names.join(", ")));
    };
    auto* row = new QHBoxLayout();
    for (auto [label, act] : {std::pair{"Ghost Selected", "ghost"}, std::pair{"Unghost Selected", "unghost"}, std::pair{"Unghost All", "unghostAll"}}) {
        auto* b = new QPushButton(label, win);
        const QString action = act;
        QObject::connect(b, &QPushButton::clicked, win, [action, refresh] {
            exec("ghosting", QJsonObject{{"action", action}});
            refresh();
        });
        row->addWidget(b);
    }
    v->addLayout(row);
    refresh();
    keep_up(win, refresh);
    return win;
}

// ---------------------------------------------------------------------------------------------------------------------
// Pictures

QImage read_picture(const QString& file) {
    QImage img(file);
    if (!img.isNull()) return img;
    // What Qt doesn't read, such as OpenEXR.
    int w = 0, h = 0;
    unsigned char* d = aztek_image_load(file.toUtf8().constData(), &w, &h);
    if (!d) return {};
    img = QImage(d, w, h, w * 4, QImage::Format_RGBA8888).copy();
    aztek_image_free(d, w, h);
    return img;
}

class Picture : public QWidget {
public:
    using QWidget::QWidget;
    void show_image(const QImage& i) {
        image_ = i;
        update();
    }
protected:
    void paintEvent(QPaintEvent*) override {
        QPainter p(this);
        p.fillRect(rect(), Qt::black);
        if (image_.isNull()) return;
        // Never larger than it is, and in proportion when the window is smaller.
        QSize s = image_.size();
        if (s.width() > width() || s.height() > height()) s.scale(size(), Qt::KeepAspectRatio);
        p.setRenderHint(QPainter::SmoothPixmapTransform);
        p.drawImage(QRect(QPoint((width() - s.width()) / 2, (height() - s.height()) / 2), s), image_);
    }
private:
    QImage image_;
};

// ---------------------------------------------------------------------------------------------------------------------
// The Content Browser: the project's files and the examples. Double-click brings one into the scene.

QWidget* content_browser(QWidget* parent) {
    auto* win = shell(parent, "Content Browser", 760, 460);
    win->setObjectName("contentBrowser");
    auto* v = new QVBoxLayout(win);
    auto* bar = new QHBoxLayout();
    auto* where = new QComboBox(win);
    const QString project = ask("workspace", QJsonObject{{"query", true}, {"queried", QJsonArray{"rootDirectory"}}}).toString();
    if (!examples_folder().isEmpty()) where->addItem("Examples", examples_folder());
    if (!project.isEmpty()) where->addItem("Project", project);
    where->addItem("Home", QDir::homePath());
    bar->addWidget(where);
    auto* search = new QLineEdit(win);
    search->setPlaceholderText("Search...");
    search->setClearButtonEnabled(true);
    bar->addWidget(search, 1);
    v->addLayout(bar);
    auto* split = new QSplitter(win);
    v->addWidget(split, 1);
    auto* tree = new QTreeWidget(split);
    tree->setHeaderHidden(true);
    auto* list = new QListWidget(split);
    split->setSizes({220, 540});
    static const QStringList kKinds{"*.ma", "*.mb", "*.obj", "*.fbx", "*.gltf", "*.glb", "*.abc", "*.usd", "*.usda", "*.usdc", "*.usdz", "*.ply", "*.stl"};
    // A folder's own folders are read when it is opened.
    auto read_folders = [](QTreeWidgetItem* it) {
        qDeleteAll(it->takeChildren());
        const QDir dir(it->data(0, Qt::UserRole).toString());
        for (const QFileInfo& f : dir.entryInfoList(QDir::Dirs | QDir::NoDotAndDotDot, QDir::Name)) {
            auto* sub = new QTreeWidgetItem(it, {f.fileName()});
            sub->setData(0, Qt::UserRole, f.absoluteFilePath());
            if (!QDir(f.absoluteFilePath()).entryList(QDir::Dirs | QDir::NoDotAndDotDot).isEmpty()) sub->setChildIndicatorPolicy(QTreeWidgetItem::ShowIndicator);
        }
    };
    auto read_files = [tree, list, search] {
        list->clear();
        if (!tree->currentItem()) return;
        // With something to search for, the folders below too.
        const QString words = search->text().trimmed();
        QDirIterator files(tree->currentItem()->data(0, Qt::UserRole).toString(), kKinds, QDir::Files, words.isEmpty() ? QDirIterator::NoIteratorFlags : QDirIterator::Subdirectories);
        while (files.hasNext() && list->count() < 2000) {
            const QFileInfo f(files.next());
            if (!f.fileName().contains(words, Qt::CaseInsensitive)) continue;
            auto* it = new QListWidgetItem(f.fileName(), list);
            it->setData(Qt::UserRole, f.absoluteFilePath());
            it->setToolTip(f.absoluteFilePath());
        }
        list->sortItems();
    };
    auto root = [tree, where, read_folders, read_files] {
        QSignalBlocker block(tree);
        tree->clear();
        auto* top = new QTreeWidgetItem(tree, {where->currentText()});
        top->setData(0, Qt::UserRole, where->currentData());
        read_folders(top);
        top->setExpanded(true);
        tree->setCurrentItem(top);
        read_files();
    };
    root();
    auto* wait = new QTimer(win);
    wait->setSingleShot(true);
    wait->setInterval(250);
    QObject::connect(wait, &QTimer::timeout, win, read_files);
    QObject::connect(where, &QComboBox::currentIndexChanged, win, root);
    QObject::connect(search, &QLineEdit::textChanged, wait, [wait] { wait->start(); });
    QObject::connect(tree, &QTreeWidget::itemExpanded, win, read_folders);
    QObject::connect(tree, &QTreeWidget::currentItemChanged, win, read_files);
    QObject::connect(list, &QListWidget::itemDoubleClicked, win, [](QListWidgetItem* it) { import_file(it->data(Qt::UserRole).toString()); });
    list->setContextMenuPolicy(Qt::CustomContextMenu);
    QObject::connect(list, &QWidget::customContextMenuRequested, win, [list](const QPoint& at) {
        const QListWidgetItem* it = list->itemAt(at);
        if (!it) return;
        const QString f = it->data(Qt::UserRole).toString();
        const bool scene = f.endsWith(".ma", Qt::CaseInsensitive) || f.endsWith(".mb", Qt::CaseInsensitive);
        QMenu m;
        if (scene)
            m.addAction("Open", [f] {
                if (auto* mw = qobject_cast<MainWindow*>(main_window_widget()); mw && mw->confirm_unsaved()) mw->open_file(f);
            });
        m.addAction("Import", [f] { import_file(f); });
        if (scene) m.addAction("Reference", [f] { exec("file", QJsonObject{{"args", QJsonArray{f}}, {"reference", true}, {"namespace", QFileInfo(f).completeBaseName()}}); });
        m.exec(list->viewport()->mapToGlobal(at));
    });
    return win;
}

// ---------------------------------------------------------------------------------------------------------------------
// Batch rendering

struct Batch {
    QPointer<QProcess> proc;
    std::unique_ptr<QTemporaryDir> tmp;
    QStringList files;
};
Batch& batch() {
    static Batch b;
    return b;
}

} // namespace

QWidget* make_shelf_window(const QString& id, QWidget* parent) {
    if (id == "typeMesh") return type_window(parent);
    if (id == "motionTrailEditor") return motion_trail_editor(parent);
    if (id == "ghostEditor") return ghost_editor(parent);
    if (id == "contentBrowser") return content_browser(parent);
    return nullptr;
}

void create_svg_mesh(QWidget* parent) {
    const QString file = QFileDialog::getOpenFileName(parent, "SVG", QString(), "SVG (*.svg)");
    if (file.isEmpty()) return;
    QFile f(file);
    if (!f.open(QIODevice::ReadOnly)) {
        log(QString("// Error: %1 can't be read //").arg(file), 2);
        return;
    }
    QString error;
    const QPainterPath path = read_svg(&f, &error);
    if (!error.isEmpty()) log(QString("// Warning: %1: %2 //").arg(file, error), 4);
    const QRectF box = path.boundingRect();
    const double size = std::max(box.width(), box.height());
    // Ten units on its longer side, centred, a tenth of that deep.
    make_outline_mesh(size > 0 ? loops_of(path, 10.0 / size, box.center(), 6) : QJsonArray(), 1.0, "svgMesh1");
}

void show_pictures(const QString& title, const QStringList& files, double fps) {
    if (files.isEmpty()) return;
    auto* win = shell(main_window_widget(), title, 700, 480);
    win->setObjectName("pictureViewer");
    win->setAttribute(Qt::WA_DeleteOnClose);
    // Read once: a movie's frames are deleted when it has been made.
    auto images = std::make_shared<QList<QImage>>();
    for (const QString& f : files)
        if (QImage i = read_picture(f); !i.isNull()) images->append(i);
    if (images->isEmpty()) {
        log("// Warning: none of the pictures could be read //", 4);
        delete win;
        return;
    }
    auto* v = new QVBoxLayout(win);
    auto* view = new Picture(win);
    v->addWidget(view, 1);
    auto* row = new QHBoxLayout();
    auto* play = new QPushButton("Play", win);
    play->setCheckable(true);
    auto* slider = new QSlider(Qt::Horizontal, win);
    slider->setRange(0, int(images->size()) - 1);
    auto* label = new QLabel(win);
    row->addWidget(play);
    row->addWidget(slider, 1);
    row->addWidget(label);
    v->addLayout(row);
    auto show = [=](int i) {
        view->show_image(images->at(i));
        label->setText(QString("%1 / %2").arg(i + 1).arg(images->size()));
    };
    QObject::connect(slider, &QSlider::valueChanged, win, show);
    auto* timer = new QTimer(win);
    timer->setTimerType(Qt::PreciseTimer);
    timer->setInterval(int(1000.0 / std::max(1.0, fps)));
    QObject::connect(timer, &QTimer::timeout, win, [slider] { slider->setValue(slider->value() >= slider->maximum() ? 0 : slider->value() + 1); });
    QObject::connect(play, &QPushButton::toggled, win, [play, timer](bool on) {
        play->setText(on ? "Stop" : "Play");
        if (on) timer->start();
        else timer->stop();
    });
    play->setEnabled(images->size() > 1);
    const QSize s = images->first().size();
    win->resize(std::clamp(s.width() + 24, 320, 1400), std::clamp(s.height() + 70, 240, 1000));
    show(0);
    if (images->size() > 1) play->setChecked(true);
    win->show();
}

void batch_render() {
    Batch& b = batch();
    if (b.proc) {
        log("// Warning: a batch render is under way; cancel it first //", 4);
        return;
    }
    b.tmp = std::make_unique<QTemporaryDir>();
    b.files.clear();
    const QString scene = state()["file"].toString();
    const QString file = b.tmp->filePath((scene.isEmpty() ? QString("untitled") : QFileInfo(scene).completeBaseName()) + ".ma");
    exec_quiet("file", QJsonObject{{"args", QJsonArray{file}}, {"exportAll", true}, {"type", "mayaAscii"}});
    if (!b.tmp->isValid() || !QFileInfo::exists(file)) {
        log("// Error: Batch Render could not write the scene //", 2);
        return;
    }
    // The images folder of the project that is open here; the file name prefix, folders and all, goes under it.
    const QString temp = ask("renderSettings", QJsonObject{{"fullPathTemp", true}}).toArray().at(0).toString();
    const QString dir = temp.isEmpty() ? QDir::homePath() + "/images" : QFileInfo(temp).absolutePath();
    QDir().mkpath(dir);
    auto* p = new QProcess(qApp);
    b.proc = p;
    QObject::connect(p, &QProcess::readyReadStandardOutput, p, [p] {
        for (const QString& l : QString::fromUtf8(p->readAllStandardOutput()).split('\n', Qt::SkipEmptyParts)) {
            batch().files << l.trimmed();
            log("// Batch render wrote " + l.trimmed() + " //");
        }
    });
    QObject::connect(p, &QProcess::readyReadStandardError, p, [p] {
        for (const QString& l : QString::fromUtf8(p->readAllStandardError()).split('\n', Qt::SkipEmptyParts)) log("// Batch render: " + l + " //");
    });
    QObject::connect(p, &QProcess::finished, p, [p](int code, QProcess::ExitStatus how) {
        if (batch().proc == p) {
            batch().proc = nullptr;
            const bool ok = how == QProcess::NormalExit && code == 0;
            log(ok ? QString("// Batch render finished: %1 picture%2 //").arg(batch().files.size()).arg(batch().files.size() == 1 ? "" : "s") : QString("// Error: Batch render failed (exit code %1) //").arg(code), ok ? 3 : 2);
        }
        p->deleteLater();
    });
    QObject::connect(p, &QProcess::errorOccurred, p, [p](QProcess::ProcessError e) {
        if (e != QProcess::FailedToStart) return;
        log("// Error: Batch Render could not start: " + p->errorString() + " //", 2);
        batch().proc = nullptr;
        p->deleteLater();
    });
    // Closing Aztek leaves no render behind it.
    QObject::connect(qApp, &QCoreApplication::aboutToQuit, p, [p] {
        p->kill();
        p->waitForFinished(2000);
    });
    log("// Batch render started, into " + dir + " //");
    p->start(QCoreApplication::applicationFilePath(), {"-render", "-rd", dir, file});
}

void cancel_batch_render() {
    QProcess* p = batch().proc;
    if (!p) {
        log("// Warning: there is no batch render to cancel //", 4);
        return;
    }
    batch().proc = nullptr;
    p->kill();
    log("// Batch render cancelled //");
}

void show_batch_render() {
    if (batch().files.isEmpty()) {
        log("// Warning: there is no batch rendered picture to show yet //", 4);
        return;
    }
    const QJsonValue fps = ask("playbackOptions", QJsonObject{{"query", true}, {"queried", QJsonArray{"framesPerSecond"}}});
    show_pictures("Batch Render", batch().files, fps.toDouble(24.0));
}

void smart_extrude() {
    if (exec("polyExtrude").isUndefined()) return;
    mel("setToolTo moveSuperContext;");
    Host::get()->poke();
}

} // namespace az
