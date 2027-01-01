#include "nodeeditor.h"
#include "host.h"
#include "markingmenu.h"
#include "themes.h"

#include <QJsonArray>
#include <QJsonDocument>
#include <QKeyEvent>
#include <QLineEdit>
#include <QMenu>
#include <QMouseEvent>
#include <QPainter>
#include <QPainterPath>
#include <QWheelEvent>
#include <algorithm>
#include <cmath>

namespace az {

namespace {
const int kHeader = 22, kRow = 16, kMinWidth = 170;

QFont title_font(QFont f) {
    f.setBold(true);
    return f;
}

QFont row_font(QFont f) {
    if (f.pointSizeF() > 0) f.setPointSizeF(f.pointSizeF() * 0.95);
    return f;
}

QColor node_ink(const QColor& bg) { return bg.lightness() > 140 ? QColor(20, 20, 20) : QColor(244, 244, 244); }

QColor node_color(const QString& type) {
    if (type == "transform" || type == "joint") return QColor(120, 90, 60);
    if (type == "mesh" || type == "nurbsCurve" || type == "camera" || type == "locator") return QColor(70, 110, 70);
    if (type.startsWith("animCurve")) return QColor(120, 60, 120);
    if (type.startsWith("poly")) return QColor(60, 90, 130);
    if (type == "skinCluster" || type == "blendShape" || type == "cluster") return QColor(130, 80, 60);
    return QColor(85, 85, 90);
}
} // namespace

NodeEditor::NodeEditor(QWidget* parent) : QWidget(parent) {
    setObjectName("nodeEditor");
    setFocusPolicy(Qt::StrongFocus);
    setMinimumSize(400, 300);
    connect(Host::get(), &Host::sceneChanged, this, [this] {
        if (isVisible() && !roots_.isEmpty()) refresh();
    });
}

void NodeEditor::graph_selection(int depth) {
    depth_ = depth;
    roots_.clear();
    for (const QJsonValue& v : state()["selection"].toArray()) roots_ << v.toString().section('.', 0, 0);
    refresh();
    // Lay out from scratch: a new graph.
    update();
}

void NodeEditor::add_selected() {
    for (const QJsonValue& v : state()["selection"].toArray()) {
        QString n = v.toString().section('.', 0, 0);
        if (!roots_.contains(n)) roots_ << n;
    }
    refresh();
}

void NodeEditor::add_nodes(const QStringList& names, int mode) {
    for (const QString& n : names) {
        if (n.isEmpty()) continue;
        if (mode > 0) asked_modes_[n] = mode;
        if (!roots_.contains(n)) roots_ << n;
    }
    refresh();
}

void NodeEditor::place_node(const QString& name, QPointF at) {
    add_nodes({name});
    for (NodeBox& n : nodes_)
        if (n.name == name) {
            n.pos = to_graph(at) - QPointF(n.width / 2.0, kHeader / 2.0);
            placed_[name] = n.pos;
            break;
        }
}

bool NodeEditor::wired(const QString& name) const {
    for (const Edge& e : edges_)
        if (e.src == name || e.dst == name) return true;
    return false;
}

void NodeEditor::clear_graph() {
    roots_.clear();
    nodes_.clear();
    edges_.clear();
    sel_.clear();
    update();
}

void NodeEditor::refresh() {
    QJsonObject arg{{"roots", QJsonArray::fromStringList(roots_)}, {"depth", depth_}};
    QString text = QString::fromUtf8(QJsonDocument(arg).toJson(QJsonDocument::Compact));
    load(query("nodeGraph", text).toObject());
}

void NodeEditor::load(const QJsonObject& data) {
    QHash<QString, int> modes;
    for (const NodeBox& n : nodes_) modes[n.name] = n.mode;
    nodes_.clear();
    for (const QJsonValue& v : data["nodes"].toArray()) {
        QJsonObject o = v.toObject();
        NodeBox b;
        b.name = o["name"].toString();
        b.type = o["type"].toString();
        for (const QJsonValue& a : o["attrs"].toArray()) {
            QJsonObject ao = a.toObject();
            QString an = ao["name"].toString();
            b.attrs << an;
            if (ao["input"].toBool()) b.inputs << an;
            if (ao["output"].toBool()) b.outputs << an;
        }
        // What a node gives first, then what it takes, as the reference lists them.
        std::stable_sort(b.attrs.begin(), b.attrs.end(), [&b](const QString& x, const QString& y) {
            const bool ox = b.outputs.contains(x) && !b.inputs.contains(x), oy = b.outputs.contains(y) && !b.inputs.contains(y);
            return ox && !oy;
        });
        b.mode = asked_modes_.contains(b.name) ? asked_modes_.take(b.name) : modes.value(b.name, 2);
        nodes_.append(b);
    }
    edges_.clear();
    for (const QJsonValue& v : data["edges"].toArray()) {
        QJsonArray e = v.toArray();
        edges_.append({e.at(0).toString(), e.at(1).toString(), e.at(2).toString(), e.at(3).toString()});
    }
    for (NodeBox& b : nodes_)
        for (const Edge& e : edges_) {
            if (e.src == b.name && !b.connected.contains(e.src_attr)) b.connected << e.src_attr;
            if (e.dst == b.name && !b.connected.contains(e.dst_attr)) b.connected << e.dst_attr;
        }
    layout_new();
    update();
}

// New nodes go in columns by how many connections upstream they sit.
void NodeEditor::layout_new() {
    QHash<QString, int> depth;
    for (const NodeBox& n : nodes_) depth[n.name] = 0;
    for (int pass = 0; pass < nodes_.size() + 1; ++pass)
        for (const Edge& e : edges_)
            if (depth.contains(e.dst) && depth.contains(e.src) && depth[e.dst] < depth[e.src] + 1 && depth[e.src] < nodes_.size()) depth[e.dst] = depth[e.src] + 1;
    // Measure in graph coordinates. Only positions chosen by the user stay fixed on reflow.
    const QFontMetricsF title(title_font(font()), this), row(row_font(font()), this);
    QVector<double> columns(nodes_.size() + 1, 0.0);
    for (NodeBox& n : nodes_) {
        n.width = qMax(double(kMinWidth), title.horizontalAdvance(n.name) + 16);
        for (const QString& attr : shown_attrs(n)) n.width = qMax(n.width, row.horizontalAdvance(attr) + 20);
        double& width = columns[depth[n.name]];
        width = qMax(width, n.width);
    }
    double x = 0;
    for (double& column : columns) {
        const double width = column;
        column = x;
        x += width + 90;
    }
    QHash<int, double> y;
    for (NodeBox& n : nodes_) {
        int c = depth[n.name];
        if (placed_.contains(n.name)) {
            n.pos = placed_.value(n.name);
            y[c] = qMax(y.value(c), n.pos.y() + box_rect(n).height() / zoom_ + 20);
            continue;
        }
        n.pos = QPointF(columns[c], y.value(c));
        y[c] = n.pos.y() + kHeader + shown_attrs(n).size() * kRow + 24;
    }
}

void NodeEditor::changeEvent(QEvent* e) {
    QWidget::changeEvent(e);
    if (e->type() == QEvent::FontChange) layout_new();
}

QStringList NodeEditor::shown_attrs(const NodeBox& n) const {
    if (n.mode == 1) return {};
    if (n.mode == 3) return n.attrs;
    QStringList out;
    for (const QString& a : n.attrs)
        if (n.connected.contains(a)) out << a;
    for (const QString& c : n.connected)
        if (!out.contains(c)) out << c;
    return out;
}

QRectF NodeEditor::box_rect(const NodeBox& n) const {
    QPointF p = to_screen(n.pos);
    return QRectF(p, QSizeF(n.width * zoom_, (kHeader + shown_attrs(n).size() * kRow + 4) * zoom_));
}

QPointF NodeEditor::port_pos(const NodeBox& n, const QString& attr, bool output) const {
    QRectF r = box_rect(n);
    QStringList s = shown_attrs(n);
    int i = s.indexOf(attr);
    double y = i < 0 ? r.top() + kHeader * zoom_ * 0.5 : r.top() + (kHeader + (i + 0.5) * kRow) * zoom_;
    return QPointF(output ? r.right() : r.left(), y);
}

void NodeEditor::paintEvent(QPaintEvent*) {
    QPainter p(this);
    p.setRenderHint(QPainter::Antialiasing);
    const bool classic = classic_theme();
    const QColor canvasBg = classic ? QColor(50, 50, 52) : palette().color(QPalette::Base);
    const QColor edgeSel = classic ? QColor(255, 220, 90) : theme_color("hi");
    const QColor edgeOn = classic ? QColor(150, 220, 255) : theme_color("hi").lighter(125);
    const QColor edgeNormal = classic ? QColor(140, 180, 200) : theme_color("dim");
    const QColor wirePreview = classic ? QColor(255, 255, 160) : theme_color("hi").lighter(150);
    const QColor nodeFill = classic ? QColor(62, 62, 66) : theme_color("button");
    const QColor nodeBorder = classic ? QColor(25, 25, 25) : theme_color("border");
    const QColor nodeSelectedBorder = classic ? QColor(255, 255, 255) : theme_color("hi");
    const QColor portRing = classic ? QColor(25, 25, 25) : theme_color("border");
    const QColor portFill = classic ? QColor(200, 200, 200) : palette().color(QPalette::BrightText);
    const QColor attrOnInk = classic ? QColor(240, 240, 200) : theme_color("bright");
    const QColor attrOffInk = classic ? QColor(195, 195, 195) : theme_color("text");
    const QColor portOn = classic ? QColor(240, 200, 90) : theme_color("hi");
    const QColor portOff = classic ? QColor(150, 150, 150) : theme_color("dim");
    const QColor emptyInk = classic ? QColor(170, 170, 170) : theme_color("dim");
    p.fillRect(rect(), canvasBg);
    QHash<QString, const NodeBox*> by;
    for (const NodeBox& n : nodes_) by[n.name] = &n;
    auto wire = [&](QPointF a, QPointF b, QColor c, double w) {
        QPainterPath path(a);
        double dx = qMax(40.0 * zoom_, std::abs(b.x() - a.x()) * 0.5);
        path.cubicTo(a + QPointF(dx, 0), b - QPointF(dx, 0), b);
        p.setPen(QPen(c, w));
        p.setBrush(Qt::NoBrush);
        p.drawPath(path);
    };
    for (int i = 0; i < edges_.size(); ++i) {
        const Edge& e = edges_[i];
        if (!by.contains(e.src) || !by.contains(e.dst)) continue;
        bool on = sel_edges_.contains(i) || sel_.contains(e.src) || sel_.contains(e.dst);
        wire(port_pos(*by[e.src], e.src_attr, true), port_pos(*by[e.dst], e.dst_attr, false), sel_edges_.contains(i) ? edgeSel : on ? edgeOn : edgeNormal, sel_edges_.contains(i) ? 2.5 : 1.5);
    }
    if (mode_ == Mode::Wire) {
        const NodeBox* n = by.value(wire_node_);
        if (n) {
            QPointF a = port_pos(*n, wire_attr_, wire_from_output_);
            if (wire_from_output_) wire(a, wire_to_, wirePreview, 1.5);
            else wire(wire_to_, a, wirePreview, 1.5);
        }
    }
    const QFont title = title_font(font()), row = row_font(font());
    auto label = [&](QPointF at, double width, double height, const QString& text) {
        p.save();
        p.translate(at);
        p.scale(zoom_, zoom_);
        p.drawText(QRectF(0, 0, width, height), Qt::AlignVCenter | Qt::AlignLeft, text);
        p.restore();
    };
    for (const NodeBox& n : nodes_) {
        QRectF r = box_rect(n);
        if (!r.intersects(rect())) continue;
        p.setPen(QPen(sel_.contains(n.name) ? nodeSelectedBorder : nodeBorder, sel_.contains(n.name) ? 2 : 1));
        p.setBrush(nodeFill);
        p.drawRoundedRect(r, 4, 4);
        QRectF head(r.topLeft(), QSizeF(r.width(), kHeader * zoom_));
        p.setPen(Qt::NoPen);
        const QColor headColour = node_color(n.type);
        p.setBrush(headColour);
        p.drawRoundedRect(head, 4, 4);
        p.setPen(classic ? QColor(240, 240, 240) : node_ink(headColour));
        p.setFont(title);
        label(head.topLeft() + QPointF(6 * zoom_, 0), n.width - 12, kHeader, n.name);
        p.setFont(row);
        // The two ports on the title stand for every input and every output: a wire from one asks which.
        for (bool out : {false, true}) {
            p.setPen(QPen(portRing, 1));
            p.setBrush(portFill);
            p.drawEllipse(port_pos(n, QString(), out), 4.0 * zoom_, 4.0 * zoom_);
        }
        QStringList s = shown_attrs(n);
        for (int i = 0; i < s.size(); ++i) {
            double y = r.top() + (kHeader + i * kRow) * zoom_;
            p.setPen(n.connected.contains(s[i]) ? attrOnInk : attrOffInk);
            label(QPointF(r.left() + 8 * zoom_, y), n.width - 16, kRow, s[i]);
            auto port = [&](QPointF c, bool on) {
                p.setPen(QPen(portRing, 1));
                p.setBrush(on ? portOn : portOff);
                p.drawEllipse(c, 3.5 * zoom_, 3.5 * zoom_);
            };
            double cy = y + kRow * zoom_ * 0.5;
            if (n.inputs.contains(s[i]) || !n.outputs.contains(s[i])) port(QPointF(r.left(), cy), n.connected.contains(s[i]));
            if (n.outputs.contains(s[i]) || !n.inputs.contains(s[i])) port(QPointF(r.right(), cy), n.connected.contains(s[i]));
        }
    }
    if (mode_ == Mode::Marquee) {
        p.setPen(QPen(classic ? QColor(255, 255, 255) : theme_color("hi"), 1, Qt::DashLine));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(press_, last_));
    }
    p.setPen(emptyInk);
    p.setFont(font());
    if (nodes_.isEmpty()) p.drawText(rect(), Qt::AlignCenter, "Select nodes, then press the Input and Output Connections button or Tab to create a node.");
}

void NodeEditor::mousePressEvent(QMouseEvent* e) {
    setFocus();
    press_ = last_ = e->position();
    if (e->modifiers() & Qt::AltModifier) {
        mode_ = e->button() == Qt::RightButton ? Mode::Zoom : Mode::Pan;
        return;
    }
    if (e->button() == Qt::MiddleButton) {
        mode_ = Mode::Pan;
        return;
    }
    if (e->button() == Qt::RightButton) {
        open_marking_menu(e->position(), e->globalPosition().toPoint());
        return;
    }
    if (e->button() != Qt::LeftButton) return;
    QPointF at = e->position();
    // Ports first.
    for (int k = nodes_.size() - 1; k >= 0; --k) {
        const NodeBox& n = nodes_[k];
        for (const QString& a : shown_attrs(n))
            for (bool out : {true, false})
                if ((port_pos(n, a, out) - at).manhattanLength() < 10) {
                    mode_ = Mode::Wire;
                    wire_node_ = n.name;
                    wire_attr_ = a;
                    wire_from_output_ = out;
                    wire_to_ = at;
                    return;
                }
    }
    for (int k = nodes_.size() - 1; k >= 0; --k) {
        const NodeBox& n = nodes_[k];
        for (bool out : {true, false})
            if ((port_pos(n, QString(), out) - at).manhattanLength() < 10) {
                mode_ = Mode::Wire;
                wire_node_ = n.name;
                wire_attr_.clear();
                wire_from_output_ = out;
                wire_to_ = at;
                return;
            }
    }
    for (int k = nodes_.size() - 1; k >= 0; --k) {
        const NodeBox& n = nodes_[k];
        if (box_rect(n).contains(at)) {
            bool shift = e->modifiers() & (Qt::ShiftModifier | Qt::ControlModifier);
            if (!sel_.contains(n.name)) {
                if (!shift) sel_.clear();
                sel_.insert(n.name);
            } else if (shift) {
                sel_.remove(n.name);
            }
            sel_edges_.clear();
            mode_ = Mode::Move;
            QJsonArray names;
            for (const QString& s : sel_) names.append(s);
            exec_quiet("select", QJsonObject{{"args", names}, {"noExpand", true}});
            Host::get()->poke();
            update();
            return;
        }
    }
    // A connection under the cursor.
    QHash<QString, const NodeBox*> by;
    for (const NodeBox& n : nodes_) by[n.name] = &n;
    sel_edges_.clear();
    for (int i = 0; i < edges_.size(); ++i) {
        const Edge& ed = edges_[i];
        if (!by.contains(ed.src) || !by.contains(ed.dst)) continue;
        QPointF a = port_pos(*by[ed.src], ed.src_attr, true), b = port_pos(*by[ed.dst], ed.dst_attr, false);
        double dx = qMax(40.0 * zoom_, std::abs(b.x() - a.x()) * 0.5);
        for (int s = 0; s <= 24; ++s) {
            double t = s / 24.0, u = 1 - t;
            QPointF c = a * u * u * u + (a + QPointF(dx, 0)) * 3 * u * u * t + (b - QPointF(dx, 0)) * 3 * u * t * t + b * t * t * t;
            if ((c - at).manhattanLength() < 7) {
                sel_edges_.insert(i);
                update();
                return;
            }
        }
    }
    mode_ = Mode::Marquee;
}

void NodeEditor::open_marking_menu(QPointF at, QPoint global) {
    for (auto it = nodes_.crbegin(); it != nodes_.crend(); ++it) {
        if (!box_rect(*it).contains(at)) continue;
        const QString name = it->name;
        QList<MarkItem> items{{name + "...", -1, [name] {
            exec("select", QJsonObject{{"args", QJsonArray{name}}, {"noExpand", true}});
            mel("AttributeEditor;");
        }}};
        if (ask("ls", QJsonObject{{"materials", true}}).toArray().contains(name)) {
            items.append({"Assign Material To Selection", 0, [name] { exec("hyperShade", QJsonObject{{"assign", name}}); }});
            items.append({"Select Objects with Material", 2, [name] { exec("hyperShade", QJsonObject{{"objects", name}}); }});
        }
        MarkingMenu::show_at(global, items, window(), false, true);
        return;
    }
    MarkingMenu::show_at(global, {
        {"Create Node", 0, [this, at] { new_node_field(at.toPoint()); }},
        {"Select All", 2, [this] {
            QJsonArray names;
            for (const NodeBox& node : nodes_) names.append(node.name);
            if (!names.isEmpty()) exec("select", QJsonObject{{"args", names}, {"noExpand", true}});
        }, !nodes_.isEmpty()},
    }, window(), false, true);
}

void NodeEditor::mouseMoveEvent(QMouseEvent* e) {
    QPointF d = e->position() - last_;
    switch (mode_) {
    case Mode::Pan:
        pan_ += d;
        break;
    case Mode::Zoom: {
        double f = std::exp(d.x() * 0.005);
        QPointF g = to_graph(press_);
        zoom_ = qBound(0.1, zoom_ * f, 3.0);
        pan_ = press_ - g * zoom_;
        break;
    }
    case Mode::Move:
        for (NodeBox& n : nodes_)
            if (sel_.contains(n.name)) {
                n.pos += d / zoom_;
                placed_[n.name] = n.pos;
            }
        break;
    case Mode::Wire:
        wire_to_ = e->position();
        break;
    default:
        break;
    }
    last_ = e->position();
    update();
}

void NodeEditor::mouseReleaseEvent(QMouseEvent* e) {
    if (mode_ == Mode::Wire) {
        QPointF at = e->position();
        for (const NodeBox& n : nodes_) {
            if (n.name == wire_node_) continue;
            QString hit;
            QStringList list = shown_attrs(n);
            for (const QString& a : list)
                if ((port_pos(n, a, !wire_from_output_) - at).manhattanLength() < 12) hit = a;
            const bool on_box = box_rect(n).adjusted(-8, 0, 8, 0).contains(at);
            if (hit.isEmpty() && !on_box) continue;
            // From a title's port: which of the node's attributes the wire carries.
            if (wire_attr_.isEmpty()) {
                const NodeBox* from = nullptr;
                for (const NodeBox& x : nodes_)
                    if (x.name == wire_node_) from = &x;
                if (!from) break;
                QMenu m(this);
                m.addSection(wire_node_);
                for (const QString& a : (wire_from_output_ ? from->outputs : from->inputs)) m.addAction(a);
                QAction* c = m.exec(mapToGlobal(at.toPoint()));
                if (!c) break;
                wire_attr_ = c->text();
            }
            // Dropped on a box: let the user pick an attribute.
            if (hit.isEmpty()) {
                QMenu m(this);
                m.addSection(n.name);
                for (const QString& a : (wire_from_output_ ? n.inputs : n.outputs)) m.addAction(a);
                if (QAction* c = m.exec(mapToGlobal(at.toPoint()))) hit = c->text();
            }
            if (!hit.isEmpty()) {
                QString src = wire_from_output_ ? wire_node_ + "." + wire_attr_ : n.name + "." + hit;
                QString dst = wire_from_output_ ? n.name + "." + hit : wire_node_ + "." + wire_attr_;
                exec("connectAttr", QJsonObject{{"args", QJsonArray{src, dst}}, {"force", true}});
                break;
            }
        }
        refresh();
    } else if (mode_ == Mode::Marquee) {
        QRectF r = QRectF(press_, e->position()).normalized();
        if (!(e->modifiers() & Qt::ShiftModifier)) sel_.clear();
        for (const NodeBox& n : nodes_)
            if (r.intersects(box_rect(n)) && r.width() + r.height() > 4) sel_.insert(n.name);
        QJsonArray names;
        for (const QString& s : sel_) names.append(s);
        exec_quiet("select", names.isEmpty() ? QJsonObject{{"clear", true}} : QJsonObject{{"args", names}, {"noExpand", true}});
        Host::get()->poke();
    }
    mode_ = Mode::None;
    update();
}

void NodeEditor::wheelEvent(QWheelEvent* e) {
    QPointF g = to_graph(e->position());
    zoom_ = qBound(0.1, zoom_ * std::exp(e->angleDelta().y() / 800.0), 3.0);
    pan_ = e->position() - g * zoom_;
    update();
}

void NodeEditor::new_node_field(QPoint at) {
    auto* f = new QLineEdit(this);
    f->setPlaceholderText("node type");
    f->setGeometry(at.x(), at.y(), 200, 24);
    f->show();
    f->setFocus();
    connect(f, &QLineEdit::returnPressed, this, [this, f] {
        QString t = f->text().trimmed();
        f->deleteLater();
        if (t.isEmpty()) return;
        QJsonValue r = exec("createNode", QJsonObject{{"args", QJsonArray{t}}});
        if (r.isString()) {
            placed_[r.toString()] = to_graph(mapFromGlobal(QCursor::pos()));
            roots_ << r.toString();
            refresh();
        }
    });
    connect(f, &QLineEdit::editingFinished, f, &QObject::deleteLater);
}

void NodeEditor::keyPressEvent(QKeyEvent* e) {
    switch (e->key()) {
    case Qt::Key_Delete:
    case Qt::Key_Backspace: {
        for (int i : sel_edges_) {
            const Edge& ed = edges_[i];
            exec("disconnectAttr", QJsonObject{{"args", QJsonArray{ed.src + "." + ed.src_attr, ed.dst + "." + ed.dst_attr}}});
        }
        if (sel_edges_.isEmpty() && !sel_.isEmpty()) {
            QJsonArray names;
            for (const QString& s : sel_) names.append(s);
            exec("delete", QJsonObject{{"args", names}});
            for (const QString& s : sel_) roots_.removeAll(s);
            sel_.clear();
        }
        sel_edges_.clear();
        refresh();
        break;
    }
    case Qt::Key_Tab:
        new_node_field(mapFromGlobal(QCursor::pos()));
        break;
    case Qt::Key_1:
    case Qt::Key_2:
    case Qt::Key_3:
        // How much of each node shows: none, connected, all its attributes.
        for (NodeBox& n : nodes_)
            if (sel_.isEmpty() || sel_.contains(n.name)) n.mode = e->key() - Qt::Key_0;
        layout_new();
        update();
        break;
    case Qt::Key_F:
    case Qt::Key_A: {
        if (nodes_.isEmpty()) break;
        // F frames the selected nodes, those picked here or else those selected in the scene, at a size that reads;
        // A, or F with nothing selected, frames them all (#182). Either way they sit in the middle.
        QSet<QString> want;
        if (e->key() == Qt::Key_F) {
            want = sel_;
            if (want.isEmpty())
                for (const QJsonValue& v : state()["selection"].toArray()) want.insert(v.toString().section('.', 0, 0).section('|', -1));
        }
        QRectF box;
        for (const NodeBox& n : nodes_) {
            if (!want.isEmpty() && !want.contains(n.name) && !want.contains(n.name.section('|', -1))) continue;
            QRectF g(n.pos, QSizeF(n.width, kHeader + shown_attrs(n).size() * kRow));
            box = box.isNull() ? g : box.united(g);
        }
        if (box.isNull())
            for (const NodeBox& n : nodes_) {
                QRectF g(n.pos, QSizeF(n.width, kHeader + shown_attrs(n).size() * kRow));
                box = box.isNull() ? g : box.united(g);
            }
        zoom_ = qBound(0.1, qMin(width() / (box.width() + 120), height() / (box.height() + 120)), 1.5);
        pan_ = QPointF(width() / 2.0, height() / 2.0) - box.center() * zoom_;
        update();
        break;
    }
    default:
        QWidget::keyPressEvent(e);
    }
}

} // namespace az
