#include "traxeditor.h"
#include "host.h"
#include "themes.h"
#include "icons.h"
#include <QJsonDocument>

#include <QAction>
#include <QComboBox>
#include <QDialog>
#include <QDialogButtonBox>
#include <QFileDialog>
#include <QFileInfo>
#include <QJsonDocument>
#include <QFormLayout>
#include <QFrame>
#include <QHBoxLayout>
#include <QIcon>
#include <QInputDialog>
#include <QKeyEvent>
#include <QLabel>
#include <algorithm>
#include <QLineEdit>
#include <QLineF>
#include <QMenu>
#include <QMenuBar>
#include <QMessageBox>
#include <QMouseEvent>
#include <QPainter>
#include <QPainterPath>
#include <QPixmap>
#include <QPolygonF>
#include <QPushButton>
#include <QScrollArea>
#include <QSizePolicy>
#include <QToolBar>
#include <QVBoxLayout>
#include <QWheelEvent>
#include <cmath>
#include <functional>

namespace az {

namespace {
QColor trax_blend(const QColor& a, const QColor& b, double t) {
    return QColor(int(a.red() + (b.red() - a.red()) * t), int(a.green() + (b.green() - a.green()) * t),
                  int(a.blue() + (b.blue() - a.blue()) * t));
}
QColor trax_ink(const QColor& bg) { return bg.lightness() > 128 ? QColor(24, 24, 24) : QColor(244, 244, 244); }
// The highest Soundtrack track the engine and scene allow; keeps rows bounded.
constexpr int kMaxSoundTrack = 255;

// What the Trax Editor's clip browser asks: the file, its format and, for an export, the two ways to write the clip.
struct ClipFile {
    QString path;
    QString format = "ma";
    // 0: the clips as they are, 1: baked curves, 2: one clip of the baked result.
    int mode = 0;
};

bool ask_clip_file(QWidget* parent, const QString& title, bool save, ClipFile& out) {
    QDialog d(parent);
    d.setWindowTitle(title);
    auto* form = new QFormLayout(&d);
    auto* format = new QComboBox(&d);
    format->addItem("Ascii (*.ma)", "ma");
    format->addItem("Binary (*.mb)", "mb");
    format->addItem("FBX (*.fbx)", "fbx");
    auto* path = new QLineEdit(&d);
    auto* browse = new QPushButton("Browse...", &d);
    auto* row = new QWidget(&d);
    auto* rowl = new QHBoxLayout(row);
    rowl->setContentsMargins(0, 0, 0, 0);
    rowl->addWidget(path);
    rowl->addWidget(browse);
    form->addRow("File:", row);
    form->addRow("Format:", format);
    QComboBox* mode = nullptr;
    if (save) {
        mode = new QComboBox(&d);
        mode->addItem("Clips as they are");
        mode->addItem("Baked curves");
        mode->addItem("One baked clip");
        form->addRow("Write:", mode);
    }
    auto* buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &d);
    form->addRow(buttons);
    auto extension = [format] { return format->currentData().toString(); };
    auto choose = [&] {
        const QString filter = extension() == "fbx" ? "FBX (*.fbx)" : extension() == "mb" ? "Binary (*.mb)" : "Ascii (*.ma)";
        QString f = save ? QFileDialog::getSaveFileName(&d, title, path->text(), filter) : QFileDialog::getOpenFileName(&d, title, path->text(), filter);
        if (!f.isEmpty()) {
            if (QFileInfo(f).suffix().isEmpty()) f += "." + extension();
            path->setText(f);
        }
    };
    QObject::connect(browse, &QPushButton::clicked, &d, choose);
    QObject::connect(format, &QComboBox::currentIndexChanged, &d, [&, mode] {
        if (extension() == "fbx" && mode) {
            // FBX carries baked animation only.
            mode->setCurrentIndex(1);
            mode->setEnabled(false);
        } else if (mode) {
            mode->setEnabled(true);
        }
    });
    QObject::connect(buttons, &QDialogButtonBox::accepted, &d, &QDialog::accept);
    QObject::connect(buttons, &QDialogButtonBox::rejected, &d, &QDialog::reject);
    if (d.exec() != QDialog::Accepted || path->text().trimmed().isEmpty()) return false;
    QString f = path->text().trimmed();
    if (QFileInfo(f).suffix().isEmpty()) f += "." + extension();
    out.path = f;
    out.format = extension();
    out.mode = mode ? mode->currentIndex() : 0;
    return true;
}
} // namespace

// The toolbar's icons: drawn here in the reference's visual language, not copied from it.
static QPixmap trax_icon_pixmap(const QString& kind, bool dim) {
    QPixmap pm(24, 24);
    pm.fill(Qt::transparent);
    QPainter p(&pm);
    p.setRenderHint(QPainter::Antialiasing, true);
    const QColor orange = dim ? QColor(120, 95, 80) : QColor(226, 116, 54);
    const QColor orange_dark = dim ? QColor(95, 75, 65) : QColor(160, 72, 34);
    const QColor light = dim ? QColor(122, 122, 122) : QColor(226, 226, 226);
    const QColor red = dim ? QColor(122, 82, 82) : QColor(212, 72, 62);
    auto shape = [&](double x, double y, double w, double h, const QColor& fill, const QColor& line) {
        p.setPen(QPen(line, 1.3, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.setBrush(fill);
        p.drawRoundedRect(QRectF(x, y, w, h), 2.2, 2.2);
    };
    p.setPen(QPen(light, 1.5, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
    p.setBrush(Qt::NoBrush);
    if (kind == "create_clip") {
        shape(3, 6, 18, 12, orange, orange_dark);
        p.setPen(QPen(light, 1.1, Qt::SolidLine, Qt::RoundCap));
        p.drawLine(QPointF(6, 10), QPointF(18, 10));
        p.drawLine(QPointF(6, 14), QPointF(13, 14));
    } else if (kind == "create_blend") {
        shape(2, 4, 10, 9, orange, orange_dark);
        shape(12, 11, 10, 9, orange, orange_dark);
        QPainterPath link(QPointF(10, 9));
        link.cubicTo(QPointF(14, 9), QPointF(10, 15), QPointF(14, 15));
        p.setPen(QPen(light, 1.4, Qt::SolidLine, Qt::RoundCap));
        p.setBrush(Qt::NoBrush);
        p.drawPath(link);
        p.setPen(Qt::NoPen);
        p.setBrush(light);
        p.drawEllipse(QRectF(12.2, 13.2, 3.2, 3.2));
    } else if (kind == "get_clips") {
        p.setPen(QPen(orange_dark, 1.3, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.setBrush(orange);
        QPolygonF f;
        f << QPointF(3, 7) << QPointF(9, 7) << QPointF(11, 9) << QPointF(21, 9) << QPointF(21, 18) << QPointF(3, 18);
        p.drawPolygon(f);
        p.setPen(QPen(light, 1.5, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.drawLine(QPointF(12, 10.5), QPointF(12, 15.5));
        p.drawLine(QPointF(9.6, 13), QPointF(12, 15.5));
        p.drawLine(QPointF(14.4, 13), QPointF(12, 15.5));
    } else if (kind == "frame_all") {
        p.setPen(QPen(orange, 1.6, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.drawRect(QRectF(3, 4, 18, 16));
        p.setBrush(orange);
        p.setPen(QPen(orange_dark, 1));
        p.drawRect(QRectF(7.5, 8.5, 9, 7));
    } else if (kind == "fit_selection") {
        p.setPen(QPen(orange, 1.7, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        const double a = 3, b = 21, c = 6.5;
        p.drawLine(QPointF(a, a + c), QPointF(a, a));
        p.drawLine(QPointF(a, a), QPointF(a + c, a));
        p.drawLine(QPointF(b - c, a), QPointF(b, a));
        p.drawLine(QPointF(b, a), QPointF(b, a + c));
        p.drawLine(QPointF(a, b - c), QPointF(a, b));
        p.drawLine(QPointF(a, b), QPointF(a + c, b));
        p.drawLine(QPointF(b - c, b), QPointF(b, b));
        p.drawLine(QPointF(b, b), QPointF(b, b - c));
        p.setPen(QPen(orange_dark, 1));
        p.setBrush(orange);
        p.drawRect(QRectF(8.5, 9, 7, 6));
    } else if (kind == "frame_playback") {
        p.setPen(QPen(light, 1.6, Qt::SolidLine, Qt::RoundCap));
        p.drawLine(QPointF(5, 4), QPointF(5, 20));
        p.drawLine(QPointF(19, 4), QPointF(19, 20));
        p.setPen(QPen(orange, 1.8, Qt::SolidLine, Qt::RoundCap));
        p.drawLine(QPointF(5, 12), QPointF(19, 12));
        QPolygonF l;
        l << QPointF(5, 12) << QPointF(8.6, 9.4) << QPointF(8.6, 14.6);
        QPolygonF r;
        r << QPointF(19, 12) << QPointF(15.4, 9.4) << QPointF(15.4, 14.6);
        p.setBrush(orange);
        p.setPen(Qt::NoPen);
        p.drawPolygon(l);
        p.drawPolygon(r);
    } else if (kind == "center_time") {
        p.setPen(QPen(light, 1.4, Qt::SolidLine, Qt::RoundCap));
        p.drawLine(QPointF(12, 3), QPointF(12, 21));
        p.drawLine(QPointF(8, 4), QPointF(16, 4));
        p.drawLine(QPointF(8, 20), QPointF(16, 20));
        p.setBrush(orange);
        p.setPen(QPen(orange_dark, 1));
        QPolygonF d;
        d << QPointF(12, 7) << QPointF(16, 12) << QPointF(12, 17) << QPointF(8, 12);
        p.drawPolygon(d);
    } else if (kind == "graph" || kind == "graph_editor") {
        p.setPen(QPen(light, 1.1));
        p.drawLine(QPointF(3, 19), QPointF(21, 19));
        p.drawLine(QPointF(3, 5), QPointF(3, 19));
        QPainterPath path(QPointF(4, 17));
        path.cubicTo(QPointF(9, 17), QPointF(7, 7), QPointF(13, 8));
        path.cubicTo(QPointF(18, 9), QPointF(17, 5), QPointF(20, 6));
        p.setPen(QPen(orange, 1.8, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.setBrush(Qt::NoBrush);
        p.drawPath(path);
        p.setPen(Qt::NoPen);
        p.setBrush(light);
        p.drawEllipse(QRectF(2.2, 15.6, 3.6, 3.6));
        p.drawEllipse(QRectF(18.2, 4.2, 3.6, 3.6));
    } else if (kind == "weight") {
        p.setPen(QPen(light, 1.1));
        p.drawLine(QPointF(3, 19), QPointF(21, 19));
        QPainterPath path(QPointF(3, 15));
        path.cubicTo(QPointF(9, 4), QPointF(15, 20), QPointF(21, 8));
        p.setPen(QPen(orange, 1.8, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.setBrush(Qt::NoBrush);
        p.drawPath(path);
    } else if (kind == "load_char") {
        p.setPen(QPen(light, 1.5, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.drawEllipse(QRectF(8.2, 3, 7, 7));
        p.drawArc(QRectF(4, 11, 15, 9), 0, 180 * 16);
        p.setPen(QPen(orange, 1.8, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.drawLine(QPointF(12, 11.5), QPointF(12, 20));
        p.drawLine(QPointF(9, 17), QPointF(12, 20));
        p.drawLine(QPointF(15, 17), QPointF(12, 20));
    } else if (kind == "group") {
        p.setPen(QPen(light, 1.4, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(3, 4, 12, 12));
        p.setPen(QPen(orange, 1.7));
        p.drawRect(QRectF(9, 8, 12, 12));
    } else if (kind == "ungroup") {
        p.setPen(QPen(orange, 1.7));
        p.drawRect(QRectF(4, 7, 12, 12));
        p.setPen(QPen(light, 1.5, Qt::SolidLine, Qt::RoundCap));
        p.drawLine(QPointF(14, 4), QPointF(14, 10));
        p.drawLine(QPointF(11, 7), QPointF(17, 7));
    } else if (kind == "trim_before") {
        p.setPen(QPen(light, 1.4, Qt::SolidLine, Qt::RoundCap));
        p.drawLine(QPointF(4, 12), QPointF(20, 12));
        p.setPen(QPen(orange, 1.8, Qt::SolidLine, Qt::RoundCap));
        p.drawLine(QPointF(9, 4), QPointF(9, 20));
        QPolygonF a;
        a << QPointF(9, 12) << QPointF(5.6, 9.4) << QPointF(5.6, 14.6);
        p.setBrush(orange);
        p.setPen(Qt::NoPen);
        p.drawPolygon(a);
    } else if (kind == "trim_after") {
        p.setPen(QPen(light, 1.4, Qt::SolidLine, Qt::RoundCap));
        p.drawLine(QPointF(4, 12), QPointF(20, 12));
        p.setPen(QPen(orange, 1.8, Qt::SolidLine, Qt::RoundCap));
        p.drawLine(QPointF(15, 4), QPointF(15, 20));
        QPolygonF a;
        a << QPointF(15, 12) << QPointF(18.4, 9.4) << QPointF(18.4, 14.6);
        p.setBrush(orange);
        p.setPen(Qt::NoPen);
        p.drawPolygon(a);
    } else if (kind == "key") {
        p.setPen(QPen(orange_dark, 1.1));
        p.setBrush(orange);
        QPolygonF d;
        d << QPointF(12, 3) << QPointF(21, 12) << QPointF(12, 21) << QPointF(3, 12);
        p.drawPolygon(d);
        p.setPen(QPen(light, 1.3, Qt::SolidLine, Qt::RoundCap));
        p.drawLine(QPointF(12, 7), QPointF(12, 17));
    } else if (kind == "delete") {
        p.setPen(Qt::NoPen);
        p.setBrush(red);
        p.drawEllipse(QRectF(4, 4, 16, 16));
        p.setPen(QPen(light, 2.1, Qt::SolidLine, Qt::RoundCap));
        p.drawLine(QPointF(8, 12), QPointF(16, 12));
    } else if (kind == "dope") {
        p.setPen(QPen(orange, 1.5, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.setBrush(Qt::NoBrush);
        p.drawRect(QRectF(3, 4, 18, 16));
        for (int y : {8, 12, 16}) {
            p.setPen(QPen(light, 1.1));
            p.drawLine(QPointF(6, y), QPointF(18, y));
        }
    } else if (kind == "time_editor") {
        p.setPen(QPen(orange, 1.8, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        p.setBrush(Qt::NoBrush);
        p.drawEllipse(QRectF(3, 3, 18, 18));
        p.setPen(QPen(light, 1.5, Qt::SolidLine, Qt::RoundCap));
        p.drawLine(QPointF(12, 12), QPointF(12, 6));
        p.drawLine(QPointF(12, 12), QPointF(16, 14));
    }
    p.end();
    return pm;
}

static QIcon trax_icon(const QString& kind, bool dim) {
    return themed_icon([kind, dim](const QSize& size) {
        QPixmap pm = trax_icon_pixmap(kind, dim);
        return pm.size() == size ? pm : pm.scaled(size, Qt::KeepAspectRatio, Qt::SmoothTransformation);
    });
}

TraxCanvas::TraxCanvas(QWidget* parent) : QWidget(parent) {
    setObjectName("traxCanvas");
    setFocusPolicy(Qt::StrongFocus);
    setMouseTracking(true);
    setMinimumWidth(400);
}

QVector<TraxCanvas::TraxGroup> TraxCanvas::groups_of(int ci) const {
    QVector<TraxGroup> out;
    if (ci < 0 || ci >= chars_.size()) return out;
    for (const TraxClip& k : chars_[ci].clips) {
        if (k.groupName.isEmpty()) continue;
        bool seen = false;
        for (const TraxGroup& g : out) seen |= g.name == k.groupName;
        if (!seen) out.append({k.groupName, k.groupIndex, k.track, 0});
    }
    for (TraxGroup& g : out) {
        g.first = 1 << 30;
        int last = 0;
        for (const TraxClip& k : chars_[ci].clips)
            if (k.groupName == g.name) {
                g.first = qMin(g.first, k.track);
                last = qMax(last, k.track);
            }
        if (g.first == 1 << 30) g.first = 0;
        g.tracks = last - g.first + 1;
    }
    std::sort(out.begin(), out.end(), [](const TraxGroup& a, const TraxGroup& b) {
        if (a.index != b.index) return a.index < b.index;
        return a.name < b.name;
    });
    return out;
}

int TraxCanvas::tracks_of(int ci) const {
    // Only the clips outside a group: each group has track rows of its own.
    int max = 0;
    for (int ki = 0; ki < chars_[ci].clips.size(); ++ki) {
        if (!chars_[ci].clips[ki].groupName.isEmpty()) continue;
        max = qMax(max, preview(ci, ki).track);
    }
    return max + 1;
}

int TraxCanvas::character_height(int ci) const {
    // The header, one row per ungrouped track, then each group's header and rows.
    int h = header_h_;
    if (collapsed(ci)) return h;
    h += tracks_of(ci) * row_h_;
    for (const TraxGroup& g : groups_of(ci)) h += header_h_ + (group_collapsed(ci, g.name) ? 0 : g.tracks * row_h_);
    return h;
}

int TraxCanvas::header_top(int ci) const {
    int y = 0;
    for (int i = 0; i < ci && i < chars_.size(); ++i) y += character_height(i);
    return y;
}

int TraxCanvas::track_top(int ci, int track) const {
    return header_top(ci) + header_h_ + track * row_h_;
}

int TraxCanvas::group_header_top(int ci, const QString& name) const {
    int y = track_top(ci, tracks_of(ci));
    for (const TraxGroup& g : groups_of(ci)) {
        if (g.name == name) break;
        y += header_h_ + (group_collapsed(ci, g.name) ? 0 : g.tracks * row_h_);
    }
    return y;
}

int TraxCanvas::group_track_top(int ci, const QString& name, int track) const {
    for (const TraxGroup& g : groups_of(ci))
        if (g.name == name) return group_header_top(ci, name) + header_h_ + qMax(0, track - g.first) * row_h_;
    return group_header_top(ci, name) + header_h_ + track * row_h_;
}

int TraxCanvas::soundtrack_top() const {
    int y = 0;
    for (int i = 0; i < chars_.size(); ++i) y += character_height(i);
    return y;
}

int TraxCanvas::max_sound_track() const {
    int max = -1;
    for (int i = 0; i < sounds_.size(); ++i) max = qMax(max, preview_sound(i).track);
    return max;
}

int TraxCanvas::soundtrack_tracks() const {
    // Every used track, plus one empty row to drop a clip onto as a new track. No sounds: one Soundtrack row.
    return qMax(1, qMax(0, max_sound_track() + 2));
}

double TraxCanvas::x_of(double frame) const { return left_w_ + (frame - t0_) * tpp_; }

double TraxCanvas::frame_at(double x) const { return t0_ + (x - left_w_) / qMax(1e-9, tpp_); }

QRectF TraxCanvas::clip_rect(int ci, const TraxClip& k) const {
    double x0 = x_of(k.start), x1 = x_of(k.end);
    int top = k.groupName.isEmpty() ? track_top(ci, k.track) : group_track_top(ci, k.groupName, k.track);
    return QRectF(x0, top + 1, qMax(2.0, x1 - x0), row_h_ - 3);
}

QRectF TraxCanvas::sound_rect(int index, const TraxSound& s) const {
    Q_UNUSED(index);
    double x0 = x_of(s.start), x1 = x_of(s.end);
    int top = soundtrack_top() + qMax(0, s.track) * row_h_;
    return QRectF(x0, top + 1, qMax(2.0, x1 - x0), row_h_ - 3);
}

TraxSound TraxCanvas::preview_sound(int index) const {
    if (index < 0 || index >= sounds_.size()) return {};
    const TraxSound& o = sounds_[index];
    TraxSound k = o;
    if (mode_ == Mode::Move && grabbed_sound_ == index) {
        k.offset = o.offset + drag_frames_;
        k.start = o.start + drag_frames_;
        k.end = o.end + drag_frames_;
        k.track = qBound(0, o.track + drag_tracks_, kMaxSoundTrack);
        return k;
    }
    if (grabbed_sound_ != index || mode_ == Mode::None) return k;
    if (mode_ == Mode::SourceStart || mode_ == Mode::TimelineStart) {
        const double end_src = o.sourceStart + (o.end - o.start);
        const double new_ss = qBound(0.0, o.sourceStart + drag_frames_, qMax(0.0, end_src - 1.0));
        const double move = new_ss - o.sourceStart;
        k.sourceStart = new_ss;
        k.offset = o.offset + move;
        k.start = o.start + move;
        k.end = o.end;
    } else if (mode_ == Mode::SourceEnd || mode_ == Mode::TimelineEnd) {
        const double end_src = o.sourceStart + (o.end - o.start);
        double new_se = qMax(o.sourceStart + 1.0, end_src + drag_frames_);
        if (o.total > 0.0) new_se = qMin(new_se, o.total);
        k.sourceEnd = new_se;
        k.start = o.offset;
        k.end = o.offset + (new_se - o.sourceStart);
    }
    return k;
}

int TraxCanvas::sound_at(QPointF p) const {
    if (p.x() < left_w_) return -1;
    for (int i = sounds_.size() - 1; i >= 0; --i)
        if (sound_rect(i, preview_sound(i)).contains(p)) return i;
    return -1;
}

int TraxCanvas::sound_corner_at(int index, QPointF p) const {
    QRectF r = sound_rect(index, preview_sound(index));
    double w = qMin(24.0, r.width() / 2.0);
    if (p.x() >= r.left() && p.x() <= r.left() + w) {
        if (p.y() <= r.top() + 11) return 1;
        if (p.y() >= r.bottom() - 11) return 3;
    }
    if (p.x() >= r.right() - w && p.x() <= r.right()) {
        if (p.y() <= r.top() + 11) return 2;
        if (p.y() >= r.bottom() - 11) return 4;
    }
    return 0;
}

QString TraxCanvas::selected_sound_name() const {
    return sel_sound_ >= 0 && sel_sound_ < sounds_.size() ? sounds_[sel_sound_].name : QString();
}

bool TraxCanvas::selected_sound_muted() const {
    return sel_sound_ >= 0 && sel_sound_ < sounds_.size() && sounds_[sel_sound_].mute;
}

void TraxCanvas::toggle_sound_mute() {
    if (sel_sound_ < 0 || sel_sound_ >= sounds_.size()) return;
    const TraxSound s = sounds_[sel_sound_];
    exec("sound", QJsonObject{{"args", QJsonArray{s.name}}, {"edit", true}, {"mute", !s.mute}});
    emit edited();
}

void TraxCanvas::apply_sound_edit() {
    if (grabbed_sound_ < 0 || grabbed_sound_ >= sounds_.size()) return;
    const TraxSound o = sounds_[grabbed_sound_];
    const TraxSound k = preview_sound(grabbed_sound_);
    QJsonObject call{{"args", QJsonArray{o.name}}, {"edit", true}};
    bool changed = false;
    auto set_double = [&](const char* key, double now, double was) {
        if (qAbs(now - was) > 1e-9) {
            call[key] = now;
            changed = true;
        }
    };
    if (k.track != o.track) {
        call["track"] = k.track;
        changed = true;
    }
    set_double("offset", k.offset, o.offset);
    set_double("sourceStart", k.sourceStart, o.sourceStart);
    set_double("sourceEnd", k.sourceEnd, o.sourceEnd);
    if (!changed) return;
    exec("sound", call);
    emit edited();
}

QPair<int, int> TraxCanvas::clip_at(QPointF p) const {
    for (int ci = chars_.size() - 1; ci >= 0; --ci)
        for (int ki = chars_[ci].clips.size() - 1; ki >= 0; --ki)
            if (clip_rect(ci, preview(ci, ki)).contains(p)) return {ci, ki};
    return {-1, -1};
}

int TraxCanvas::corner_at(int ci, int ki, QPointF p) const {
    QRectF r = clip_rect(ci, preview(ci, ki));
    double w = qMin(24.0, r.width() / 2.0);
    if (p.x() >= r.left() && p.x() <= r.left() + w) {
        if (p.y() <= r.top() + 11) return 1;
        if (p.y() >= r.bottom() - 11) return 3;
    }
    if (p.x() >= r.right() - w && p.x() <= r.right()) {
        if (p.y() <= r.top() + 11) return 2;
        if (p.y() >= r.bottom() - 11) return 4;
    }
    return 0;
}

TraxClip TraxCanvas::preview(int ci, int ki) const {
    TraxClip k = chars_[ci].clips[ki];
    if (mode_ == Mode::Move && sel_.contains({ci, ki})) {
        k.start += drag_frames_;
        k.end += drag_frames_;
        k.track = qMax(0, k.track + drag_tracks_);
        return k;
    }
    if (mode_ == Mode::GroupScale && sel_.contains({ci, ki})) {
        const TraxClip& o = chars_[ci].clips[ki];
        k.start = scale_pivot_ + (o.start - scale_pivot_) * scale_factor_;
        k.end = scale_pivot_ + (o.end - scale_pivot_) * scale_factor_;
        k.scale = (k.end - k.start) / qMax(1e-6, o.sourceEnd - o.sourceStart);
        return k;
    }
    if (mode_ == Mode::None || grabbed_ != qMakePair(ci, ki)) return k;
    const TraxClip& o = chars_[ci].clips[ki];
    switch (mode_) {
    case Mode::SourceStart:
        k.sourceStart = qMin(o.sourceStart + drag_frames_, o.sourceEnd - 1);
        k.start = o.start + (k.sourceStart - o.sourceStart) * o.scale;
        k.end = o.end;
        break;
    case Mode::SourceEnd:
        k.sourceEnd = qMax(o.sourceEnd + drag_frames_, o.sourceStart + 1);
        break;
    case Mode::TimelineStart: {
        double ns = qMin(o.end - 1, o.start + drag_frames_);
        k.start = ns;
        k.scale = (o.end - ns) / qMax(1e-6, o.sourceEnd - o.sourceStart);
        break;
    }
    case Mode::TimelineEnd: {
        double ne = qMax(o.start + 1, o.end + drag_frames_);
        k.scale = (ne - o.start) / qMax(1e-6, o.sourceEnd - o.sourceStart);
        break;
    }
    default:
        break;
    }
    if (mode_ == Mode::SourceEnd || mode_ == Mode::TimelineStart || mode_ == Mode::TimelineEnd)
        k.end = k.start + qMax(0.0, k.sourceEnd - k.sourceStart) * k.scale;
    return k;
}

bool TraxCanvas::track_free(int ci, int ki, int track, double df) const {
    const TraxClip& k = chars_[ci].clips[ki];
    double s = k.start + df, e = k.end + df;
    for (int j = 0; j < chars_[ci].clips.size(); ++j) {
        if (j == ki || sel_.contains({ci, j})) continue;
        const TraxClip& o = chars_[ci].clips[j];
        if (o.groupName != k.groupName) continue;
        if (o.track == track && !(o.end <= s || o.start >= e)) return false;
    }
    return true;
}

int TraxCanvas::track_delta(int requested) const {
    int d = requested;
    while (d != 0) {
        bool ok = true;
        for (auto it = sel_.begin(); it != sel_.end() && ok; ++it) {
            int ci = it->first, ki = it->second;
            int t = chars_[ci].clips[ki].track + d;
            if (t < 0 || !track_free(ci, ki, t, drag_frames_)) ok = false;
        }
        if (ok) break;
        d += d > 0 ? -1 : 1;
    }
    return d;
}

void TraxCanvas::frame_all() {
    double lo = 1e18, hi = -1e18;
    for (const TraxCharacter& c : chars_)
        for (const TraxClip& k : c.clips) {
            lo = qMin(lo, qMin(k.start, k.sourceStart));
            hi = qMax(hi, qMax(k.end, k.sourceEnd));
        }
    for (const TraxSound& s : sounds_) {
        lo = qMin(lo, s.start);
        hi = qMax(hi, s.end);
    }
    if (lo > hi) {
        lo = 1;
        hi = 100;
    }
    double span = qMax(10.0, hi - lo);
    // The first frame happens before the scroll area has its width; 900 keeps the resting view sensible.
    tpp_ = qMax(0.02, qMax(900, width()) * 0.9 / span);
    t0_ = lo - span * 0.05;
    framed_ = true;
    update();
    emit viewChanged();
}

void TraxCanvas::frame_range(double a, double b) {
    double span = qMax(1.0, b - a);
    tpp_ = qMax(0.02, qMax(400, width()) * 0.9 / span);
    t0_ = a - span * 0.05;
    framed_ = true;
    update();
    emit viewChanged();
}

void TraxCanvas::center_time(double t) {
    t0_ = t - (qMax(0, width() - left_w_) / 2.0) / qMax(1e-9, tpp_);
    update();
    emit viewChanged();
}

void TraxCanvas::select_clip(const QString& name) {
    for (int ci = 0; ci < chars_.size(); ++ci)
        for (int ki = 0; ki < chars_[ci].clips.size(); ++ki)
            if (chars_[ci].clips[ki].name == name) {
                sel_.clear();
                sel_sound_ = -1;
                sel_.insert({ci, ki});
                sync_selection();
                update();
                return;
            }
}

void TraxCanvas::highlight_clip(const QString& name) { select_clip(name); }

void TraxCanvas::deselect_all() {
    sel_.clear();
    sel_sound_ = -1;
    sync_selection();
    update();
}

void TraxCanvas::set_row_height(int h) {
    row_h_ = qBound(16, h, 80);
    updateGeometry();
    update();
}

void TraxCanvas::sync_selection() {
    QVector<QPair<int, int>> picked;
    for (const auto& s : sel_)
        if (s.first >= 0 && s.first < chars_.size() && s.second >= 0 && s.second < chars_[s.first].clips.size()) picked.append(s);
    std::sort(picked.begin(), picked.end());
    QString name;
    if (!picked.isEmpty()) name = chars_[picked.first().first].clips[picked.first().second].name;
    if (name.isEmpty()) exec_quiet("optionVar", QJsonObject{{"remove", "clipEditorHighlightedClip"}});
    else exec_quiet("optionVar", QJsonObject{{"stringValue", QJsonArray{"clipEditorHighlightedClip", name}}});
    QJsonArray selection;
    QJsonArray selectedClips;
    for (const auto& s : picked) {
        const TraxCharacter& c = chars_[s.first];
        const TraxClip& k = c.clips[s.second];
        selection.append(QJsonObject{{"character", c.path}, {"clip", k.name}, {"source", k.source}});
        selectedClips.append(QJsonObject{{"character", c.path}, {"clip", k.name}});
    }
    if (selectedClips.isEmpty()) exec_quiet("optionVar", QJsonObject{{"remove", "clipEditorSelectedClips"}});
    else exec_quiet("optionVar", QJsonObject{{"stringValue", QJsonArray{"clipEditorSelectedClips", QString::fromUtf8(QJsonDocument(selectedClips).toJson(QJsonDocument::Compact))}}});
    Host::get()->set_trax_selection(selection);
    Host::get()->poke();
}

TraxPick TraxCanvas::pick() const {
    TraxPick p;
    if (sel_.isEmpty()) return p;
    auto s = *sel_.begin();
    if (s.first < 0 || s.first >= chars_.size()) return p;
    const TraxCharacter& c = chars_[s.first];
    if (s.second < 0 || s.second >= c.clips.size()) return p;
    p.ok = true;
    p.path = c.path;
    p.clip = c.clips[s.second];
    return p;
}

QVector<QPair<int, int>> TraxCanvas::selection() const {
    QVector<QPair<int, int>> out;
    for (const auto& s : sel_) out.append(s);
    return out;
}

QString TraxCanvas::current_character() const {
    for (const TraxCharacter& c : chars_)
        if (c.current) return c.path;
    return chars_.isEmpty() ? QString() : chars_.first().path;
}

QStringList TraxCanvas::current_sources() const {
    for (const TraxCharacter& c : chars_)
        if (c.current) return c.sources;
    return chars_.isEmpty() ? QStringList() : chars_.first().sources;
}

const TraxCharacter* TraxCanvas::character_at(int ci) const {
    return ci >= 0 && ci < chars_.size() ? &chars_[ci] : nullptr;
}

const TraxClip* TraxCanvas::clip_at_index(int ci, int ki) const {
    const TraxCharacter* c = character_at(ci);
    return c && ki >= 0 && ki < c->clips.size() ? &c->clips[ki] : nullptr;
}

void TraxCanvas::select_all() {
    sel_.clear();
    sel_sound_ = -1;
    for (int ci = 0; ci < chars_.size(); ++ci)
        for (int ki = 0; ki < chars_[ci].clips.size(); ++ki) sel_.insert({ci, ki});
    sync_selection();
    update();
}

bool TraxCanvas::blended(const TraxClip& a, const TraxClip& b) const {
    for (const QJsonValue& v : a.blends)
        if (v.toObject()["clip"].toString() == b.name) return true;
    for (const QJsonValue& v : b.blends)
        if (v.toObject()["clip"].toString() == a.name) return true;
    return false;
}

bool TraxCanvas::collides(int ci, int ki, double start, double end, int track) const {
    const TraxClip& a = chars_[ci].clips[ki];
    for (int j = 0; j < chars_[ci].clips.size(); ++j) {
        if (j == ki || sel_.contains({ci, j})) continue;
        const TraxClip& b = chars_[ci].clips[j];
        if (b.groupName != a.groupName) continue;
        if (b.track != track) continue;
        if (end <= b.start || start >= b.end) continue;
        if (blended(a, b)) continue;
        return true;
    }
    return false;
}

bool TraxCanvas::move_valid(double df, int dtrack) const {
    for (const auto& s : sel_) {
        int ci = s.first, ki = s.second;
        if (ci < 0 || ci >= chars_.size() || ki < 0 || ki >= chars_[ci].clips.size()) continue;
        const TraxClip& k = chars_[ci].clips[ki];
        int t = k.track + dtrack;
        if (t < 0) return false;
        if (collides(ci, ki, k.start + df, k.end + df, t)) return false;
    }
    return true;
}

bool TraxCanvas::scale_valid(double factor, double pivot) const {
    if (factor <= 0.0) return false;
    for (const auto& s : sel_) {
        int ci = s.first, ki = s.second;
        if (ci < 0 || ci >= chars_.size() || ki < 0 || ki >= chars_[ci].clips.size()) continue;
        const TraxClip& k = chars_[ci].clips[ki];
        double st = pivot + (k.start - pivot) * factor;
        double en = pivot + (k.end - pivot) * factor;
        if (en - st < 1.0 - 1e-9) return false;
        if (collides(ci, ki, st, en, k.track)) return false;
    }
    return true;
}

bool TraxCanvas::selection_box(QRectF& box) const {
    if (sel_.size() < 2) return false;
    double minx = 1e18, maxx = -1e18, miny = 1e18, maxy = -1e18;
    int n = 0;
    for (const auto& s : sel_) {
        int ci = s.first, ki = s.second;
        if (ci < 0 || ci >= chars_.size() || ki < 0 || ki >= chars_[ci].clips.size()) continue;
        if (collapsed(ci)) continue;
        const TraxClip& k = chars_[ci].clips[ki];
        if (!k.groupName.isEmpty() && group_collapsed(ci, k.groupName)) continue;
        QRectF r = clip_rect(ci, preview(ci, ki));
        minx = qMin(minx, r.left());
        maxx = qMax(maxx, r.right());
        miny = qMin(miny, r.top());
        maxy = qMax(maxy, r.bottom());
        ++n;
    }
    if (n < 2) return false;
    box = QRectF(minx, miny, maxx - minx, maxy - miny);
    return true;
}

int TraxCanvas::selection_handle(QPointF p, QRectF& box) const {
    if (!selection_box(box)) return 0;
    QPointF c = box.center();
    if (QLineF(p, c).length() <= 9.0) return 1;
    if (QRectF(box.left() - 14, c.y() - 12, 18, 24).contains(p)) return 2;
    if (QRectF(box.right() - 4, c.y() - 12, 18, 24).contains(p)) return 3;
    return 0;
}

void TraxCanvas::select_in_rect(QRectF r, bool add) {
    r = r.normalized();
    // A marquee selects character clips, so a Soundtrack selection no longer owns Delete.
    sel_sound_ = -1;
    // A click in empty space, not a drag: it only replaces the selection, as before.
    if (!add) sel_.clear();
    if (r.width() >= 2 || r.height() >= 2) {
        for (int ci = 0; ci < chars_.size(); ++ci) {
            if (collapsed(ci)) continue;
            for (int ki = 0; ki < chars_[ci].clips.size(); ++ki) {
                const TraxClip& k = chars_[ci].clips[ki];
                if (!k.groupName.isEmpty() && group_collapsed(ci, k.groupName)) continue;
                if (clip_rect(ci, k).intersects(r)) sel_.insert({ci, ki});
            }
        }
    }
    sync_selection();
}

void TraxCanvas::delete_selected() {
    if (sel_sound_ >= 0 && sel_sound_ < sounds_.size()) {
        const QString name = sounds_[sel_sound_].name;
        sel_sound_ = -1;
        sync_selection();
        exec("delete", QJsonObject{{"args", QJsonArray{name}}});
        emit edited();
        return;
    }
    QVector<QPair<QString, int>> picks;
    for (const auto& s : sel_)
        if (s.first >= 0 && s.first < chars_.size() && s.second >= 0 && s.second < chars_[s.first].clips.size())
            picks.append({chars_[s.first].path, chars_[s.first].clips[s.second].index});
    sel_.clear();
    sync_selection();
    for (const auto& p : picks) {
        QJsonObject call{{"args", QJsonArray{p.first}}, {"edit", true}, {"clipIndex", p.second}, {"remove", true}};
        exec("clipSchedule", call);
    }
    emit edited();
}

void TraxCanvas::trim_selected(bool before) {
    if (sel_sound_ >= 0 && sel_sound_ < sounds_.size()) {
        const TraxSound s = sounds_[sel_sound_];
        const double end_src = s.sourceStart + (s.end - s.start);
        if (before) {
            const double new_ss = qBound(0.0, s.sourceStart + (time_ - s.offset), qMax(0.0, end_src - 1.0));
            if (qAbs(new_ss - s.sourceStart) > 1e-9)
                exec("sound", QJsonObject{{"args", QJsonArray{s.name}}, {"edit", true}, {"offset", s.offset + (new_ss - s.sourceStart)}, {"sourceStart", new_ss}});
        } else {
            double new_se = qMax(s.sourceStart + 1.0, s.sourceStart + (time_ - s.offset));
            if (s.total > 0.0) new_se = qMin(new_se, s.total);
            if (qAbs(new_se - end_src) > 1e-9)
                exec("sound", QJsonObject{{"args", QJsonArray{s.name}}, {"edit", true}, {"sourceEnd", new_se}});
        }
        emit edited();
        return;
    }
    TraxPick p = pick();
    if (!p.ok) return;
    double t = time_;
    double local = p.clip.sourceStart + (t - p.clip.start) / qMax(1e-6, p.clip.scale);
    QJsonObject call{{"args", QJsonArray{p.path}}, {"edit", true}, {"clipIndex", p.clip.index}};
    if (before) {
        call["sourceStart"] = local;
        call["start"] = t;
    } else {
        call["sourceEnd"] = local;
    }
    exec("clipSchedule", call);
    emit edited();
}

void TraxCanvas::set_track_flag(int ci, int track, const QString& group, const QString& flag, bool on) {
    if (ci < 0 || ci >= chars_.size()) return;
    QVector<QPair<QString, int>> picks;
    for (const TraxClip& k : chars_[ci].clips)
        if (k.track == track && k.groupName == group) picks.append({chars_[ci].path, k.index});
    for (const auto& p : picks)
        exec("clipSchedule", QJsonObject{{"args", QJsonArray{p.first}}, {"edit", true}, {"clipIndex", p.second}, {flag, on}});
    emit edited();
}

void TraxCanvas::solo_track(int ci, int track, const QString& group) {
    if (ci < 0 || ci >= chars_.size()) return;
    bool already = false;
    for (const TraxClip& k : chars_[ci].clips)
        if (k.track == track && k.groupName == group && k.solo) already = true;
    // Only one track may be soloed: soloing a track clears every other solo. Solo and mute are exclusive on a track.
    struct Edit {
        QString path;
        int index;
        bool solo;
        bool mute;
    };
    QVector<Edit> edits;
    for (const TraxClip& k : chars_[ci].clips) {
        bool here = k.track == track && k.groupName == group;
        bool solo = !already && here;
        bool mute = k.mute;
        if (!already && here) mute = false;
        edits.append({chars_[ci].path, k.index, solo, mute});
    }
    for (const Edit& e : edits)
        exec("clipSchedule", QJsonObject{{"args", QJsonArray{e.path}}, {"edit", true}, {"clipIndex", e.index}, {"solo", e.solo}, {"mute", e.mute}});
    emit edited();
}

void TraxCanvas::mute_track(int ci, int track, const QString& group) {
    if (ci < 0 || ci >= chars_.size()) return;
    bool already = false;
    for (const TraxClip& k : chars_[ci].clips)
        if (k.track == track && k.groupName == group && k.mute) already = true;
    // Muting a soloed track ends its solo; a muted track keeps its mute when another track is soloed and un-soloed.
    struct Edit {
        QString path;
        int index;
        bool solo;
        bool mute;
    };
    QVector<Edit> edits;
    for (const TraxClip& k : chars_[ci].clips) {
        bool here = k.track == track && k.groupName == group;
        bool solo = k.solo;
        bool mute = k.mute;
        if (here) {
            mute = !already;
            if (!already) solo = false;
        }
        edits.append({chars_[ci].path, k.index, solo, mute});
    }
    for (const Edit& e : edits)
        exec("clipSchedule", QJsonObject{{"args", QJsonArray{e.path}}, {"edit", true}, {"clipIndex", e.index}, {"solo", e.solo}, {"mute", e.mute}});
    emit edited();
}

void TraxCanvas::move_track(int ci, int track, const QString& group, int dir) {
    if (ci < 0 || ci >= chars_.size()) return;
    int target = track + dir;
    if (target < 0) return;
    // Every clip on the track moves together; refuse if any would overlap a clip already on the target track.
    for (const TraxClip& k : chars_[ci].clips) {
        if (k.track != track || k.groupName != group) continue;
        for (const TraxClip& o : chars_[ci].clips)
            if (o.track == target && o.groupName == group && !(o.end <= k.start || o.start >= k.end)) return;
    }
    QVector<QPair<QString, int>> picks;
    for (const TraxClip& k : chars_[ci].clips)
        if (k.track == track && k.groupName == group) picks.append({chars_[ci].path, k.index});
    for (const auto& p : picks)
        exec("clipSchedule", QJsonObject{{"args", QJsonArray{p.first}}, {"edit", true}, {"clipIndex", p.second}, {"track", target}});
    emit edited();
}

QSize TraxCanvas::sizeHint() const {
    // Character rows plus the Soundtrack rows; there is no header after the Soundtrack.
    int h = soundtrack_top() + soundtrack_tracks() * row_h_;
    return QSize(900, qMax(h + 8, 240));
}

void TraxCanvas::set_data(const QVector<TraxCharacter>& chars, const QVector<TraxSound>& sounds, double time, double fps) {
    const QString keep_sound = selected_sound_name();
    chars_ = chars;
    sounds_ = sounds;
    time_ = time;
    fps_ = qMax(1.0, fps);
    QSet<QPair<int, int>> keep;
    for (const auto& s : sel_)
        if (s.first < chars_.size() && s.second < chars_[s.first].clips.size()) keep.insert(s);
    sel_ = keep;
    sel_sound_ = -1;
    if (!keep_sound.isEmpty())
        for (int i = 0; i < sounds_.size(); ++i)
            if (sounds_[i].name == keep_sound) {
                sel_sound_ = i;
                break;
            }
    sync_selection();
    if (!framed_) frame_all();
    updateGeometry();
    update();
    emit viewChanged();
}

void TraxCanvas::paintEvent(QPaintEvent*) {
    QPainter p(this);
    const bool classic = classic_theme();
    const QColor canvasBg = classic ? QColor(58, 58, 58) : theme_color("base");
    const QColor frameLine = classic ? QColor(72, 72, 72) : trax_blend(theme_color("base"), theme_color("text"), 0.18);
    const QColor headerBg = theme_color("section"), headerText = theme_color("sectiontext");
    const QColor headerCurBg = theme_color("hi"), headerCurText = theme_color("hitext");
    const QColor headerLeft = theme_color("button"), headerCurLeft = theme_color("hi").darker(115);
    const QColor trackBg = theme_color("alt"), trackLeft = theme_color("chrome");
    const QColor trackInactive = trax_blend(theme_color("base"), theme_color("disabled"), 0.35);
    const QColor controlLine = classic ? QColor(110, 110, 110) : theme_color("dim");
    const QColor controlOff = classic ? QColor(110, 110, 110) : theme_color("dim");
    const QColor arrowInk = classic ? QColor(205, 205, 205) : theme_color("text");
    const QColor rowLine = classic ? QColor(80, 80, 80) : theme_color("border");
    const QColor clipNormal = classic ? QColor(112, 160, 200) : trax_blend(theme_color("hi"), theme_color("base"), 0.40);
    const QColor clipSelected = classic ? QColor(250, 240, 112) : theme_color("hi");
    const QColor clipDisabled = classic ? QColor(112, 112, 112) : theme_color("disabled");
    const QColor marqueeInk = theme_color("hi");
    const QColor selectionInk = classic ? QColor(255, 255, 255) : palette().color(QPalette::BrightText);
    p.fillRect(rect(), canvasBg);
    QFont f = p.font();
    f.setPointSizeF(7.0);
    p.setFont(f);

    // Faint frame lines behind the tracks; the numbers are in the ruler under the panel.
    int step = 1;
    for (int s : {1, 2, 5, 10, 20, 50, 100, 200, 500, 1000})
        if (s * tpp_ >= 55) {
            step = s;
            break;
        }
    int first = int(std::floor(t0_ / step)) * step;
    for (int fr = first; x_of(fr) < width(); fr += step) {
        double x = x_of(fr);
        p.setPen(frameLine);
        p.drawLine(QPointF(x, 0), QPointF(x, height()));
    }

    // Characters, their tracks and the Soundtrack.
    for (int ci = 0; ci < chars_.size(); ++ci) {
        const TraxCharacter& c = chars_[ci];
        int hy = header_top(ci);
        p.fillRect(QRectF(0, hy, width(), header_h_), classic ? (c.current ? QColor(72, 126, 178) : QColor(60, 105, 150)) : (c.current ? headerCurBg : headerBg));
        p.fillRect(QRectF(0, hy, left_w_, header_h_), classic ? (c.current ? QColor(82, 140, 196) : QColor(68, 115, 162)) : (c.current ? headerCurLeft : headerLeft));
        p.setPen(classic ? QColor(Qt::white) : (c.current ? headerCurText : headerText));
        p.drawText(QRectF(16, hy, left_w_ - 20, header_h_), Qt::AlignVCenter | Qt::AlignLeft, c.name);
        p.setPen(Qt::NoPen);
        p.setBrush(classic ? QColor(20, 40, 60) : (c.current ? headerCurText : headerText));
        QPolygonF tri;
        if (collapsed(ci))
            tri << QPointF(3, hy + 5) << QPointF(3, hy + header_h_ - 5) << QPointF(10, hy + header_h_ / 2);
        else
            tri << QPointF(3, hy + 5) << QPointF(11, hy + 5) << QPointF(7, hy + header_h_ - 5);
        p.drawPolygon(tri);
        p.setBrush(Qt::NoBrush);
        bool any_solo = false;
        for (const TraxClip& k : chars_[ci].clips) any_solo |= k.solo;
        // A track row: its controls and shading. Grouped clips have rows of their own, under their group's header.
        auto draw_track = [&](int ty, int t, const QString& group) {
            bool lock = false, solo = false, mute = false;
            for (const TraxClip& k : chars_[ci].clips)
                if (k.track == t && k.groupName == group) {
                    lock |= k.lock;
                    solo |= k.solo;
                    mute |= k.mute;
                }
            bool inactive = mute || (any_solo && !solo);
            p.fillRect(QRectF(0, ty, width(), row_h_), classic ? (inactive ? QColor(46, 46, 46) : (t % 2 ? QColor(63, 63, 63) : QColor(59, 59, 59)))
                                                                : (inactive ? trackInactive : (t % 2 ? trackBg : canvasBg)));
            p.fillRect(QRectF(0, ty, left_w_, row_h_), classic ? (inactive ? QColor(42, 42, 42) : QColor(52, 52, 52)) : (inactive ? trax_blend(trackLeft, theme_color("base"), 0.4) : trackLeft));
            const int cx[5] = {4, 24, 44, 62, 78};
            for (int i = 0; i < 5; ++i) {
                p.setPen(controlLine);
                p.setBrush(Qt::NoBrush);
                p.drawRect(QRectF(cx[i], ty + 4, 16, row_h_ - 9));
            }
            p.setPen(Qt::NoPen);
            p.setBrush(lock ? QColor(235, 205, 60) : controlOff);
            p.drawRect(QRectF(cx[0] + 4, ty + 9, 8, 7));
            p.drawRect(QRectF(cx[0] + 5, ty + 6, 6, 5));
            p.setBrush(solo ? QColor(240, 225, 70) : controlOff);
            p.drawRect(QRectF(cx[1] + 3, ty + 9, 10, 5));
            p.setBrush(Qt::NoBrush);
            p.setPen(QPen(mute ? QColor(225, 60, 60) : controlOff, 1.2));
            p.drawEllipse(QRectF(cx[2] + 4, ty + 8, 8, 8));
            p.drawLine(QPointF(cx[2] + 5, ty + 9), QPointF(cx[2] + 11, ty + 15));
            p.setPen(Qt::NoPen);
            p.setBrush(arrowInk);
            QPolygonF up;
            up << QPointF(cx[3] + 8, ty + 8) << QPointF(cx[3] + 4, ty + 14) << QPointF(cx[3] + 12, ty + 14);
            p.drawPolygon(up);
            QPolygonF down;
            down << QPointF(cx[4] + 8, ty + 16) << QPointF(cx[4] + 4, ty + 10) << QPointF(cx[4] + 12, ty + 10);
            p.drawPolygon(down);
            p.setPen(rowLine);
            p.setBrush(Qt::NoBrush);
            p.drawLine(0, ty + row_h_ - 1, width(), ty + row_h_ - 1);
        };
        if (!collapsed(ci)) {
            for (int t = 0; t < tracks_of(ci); ++t) draw_track(track_top(ci, t), t, QString());
            for (const TraxGroup& g : groups_of(ci)) {
                int gy = group_header_top(ci, g.name);
                p.fillRect(QRectF(0, gy, width(), header_h_), classic ? QColor(60, 105, 150) : headerBg);
                p.fillRect(QRectF(0, gy, left_w_, header_h_), classic ? QColor(68, 115, 162) : headerLeft);
                p.setPen(classic ? QColor(Qt::white) : headerText);
                p.drawText(QRectF(16, gy, left_w_ - 20, header_h_), Qt::AlignVCenter | Qt::AlignLeft, g.name);
                p.setPen(Qt::NoPen);
                p.setBrush(classic ? QColor(20, 40, 60) : headerText);
                QPolygonF tri;
                if (group_collapsed(ci, g.name))
                    tri << QPointF(3, gy + 5) << QPointF(3, gy + header_h_ - 5) << QPointF(10, gy + header_h_ / 2);
                else
                    tri << QPointF(3, gy + 5) << QPointF(11, gy + 5) << QPointF(7, gy + header_h_ - 5);
                p.drawPolygon(tri);
                p.setBrush(Qt::NoBrush);
                if (!group_collapsed(ci, g.name))
                    for (int t = g.first; t < g.first + g.tracks; ++t) draw_track(group_track_top(ci, g.name, t), t, g.name);
            }
        }
    }

    // The Soundtrack, one row per track under every character. Each track holds its own clips; all tracks play.
    const int sy = soundtrack_top();
    const int sound_rows = soundtrack_tracks();
    const QColor soundBg = classic ? QColor(44, 92, 44) : trax_blend(theme_color("base"), QColor(44, 120, 52), 0.55);
    for (int t = 0; t < sound_rows; ++t) {
        const int y = sy + t * row_h_;
        const QColor row_bg = t == 0 ? soundBg : soundBg.lighter(106);
        p.fillRect(QRectF(0, y, width(), row_h_), row_bg);
        p.fillRect(QRectF(0, y, left_w_, row_h_), row_bg.darker(115));
        p.setPen(trax_ink(row_bg));
        p.drawText(QRectF(6, y, left_w_ - 10, row_h_), Qt::AlignVCenter | Qt::AlignLeft,
                   t == 0 ? QString("Soundtrack") : QString("Soundtrack %1").arg(t + 1));
        p.setPen(rowLine);
        p.drawLine(0, y + row_h_ - 1, width(), y + row_h_ - 1);
    }
    p.save();
    p.setClipRect(QRectF(left_w_, sy, width() - left_w_, sound_rows * row_h_));
    for (int i = 0; i < sounds_.size(); ++i) {
        const TraxSound s = preview_sound(i);
        if (s.track < 0 || s.track >= sound_rows) continue;
        QRectF r = sound_rect(i, s);
        const bool selected = i == sel_sound_;
        const QColor soundClip = s.mute ? QColor(90, 115, 90) : QColor(96, 172, 96);
        const QColor fill = selected ? QColor(190, 220, 120) : soundClip;
        p.fillRect(r, fill);
        p.setPen(selected ? QColor(245, 245, 245) : QColor(30, 55, 30));
        p.drawRect(r);
        p.setPen(trax_ink(fill));
        p.drawText(r.adjusted(3, 0, -3, 0), Qt::AlignVCenter | Qt::AlignLeft, s.name);
    }
    p.restore();

    // The blend links are drawn over the tracks after the clips, so their arrowheads are visible.

    // Clips and their links draw only on the canvas: the character and track controls on the left stay on top.
    p.save();
    p.setClipRect(QRectF(left_w_, 0, width() - left_w_, height()));

    // Clips.
    for (int ci = 0; ci < chars_.size(); ++ci) {
        if (collapsed(ci)) continue;
        for (int ki = 0; ki < chars_[ci].clips.size(); ++ki) {
            TraxClip k = preview(ci, ki);
            if (!k.groupName.isEmpty() && group_collapsed(ci, k.groupName)) continue;
            QRectF r = clip_rect(ci, k);
            if (r.right() < left_w_ || r.left() > width()) continue;
            bool selected = sel_.contains({ci, ki});
            bool any_solo = false;
            for (const TraxClip& x : chars_[ci].clips) any_solo |= x.solo;
            bool track_solo = false, track_mute = false;
            for (const TraxClip& x : chars_[ci].clips)
                if (x.track == k.track && x.groupName == k.groupName) {
                    track_solo |= x.solo;
                    track_mute |= x.mute;
                }
            bool inactive = track_mute || (any_solo && !track_solo);
            QColor fill = !k.enabled ? clipDisabled : selected ? clipSelected : clipNormal;
            if (inactive) fill = fill.darker(165);
            p.fillRect(r, fill);
            const QColor clipInk = trax_ink(fill);
            // The overlap of two blended clips is the blend: that part of each clip turns green. The schedule stores
            // the blend on one of the pair, so look at both clips' lists.
            for (int oi = 0; oi < chars_[ci].clips.size(); ++oi) {
                if (oi == ki) continue;
                const TraxClip& o = chars_[ci].clips[oi];
                bool linked = false;
                for (const QJsonValue& bv : k.blends)
                    if (bv.toObject()["clip"].toString() == o.name) linked = true;
                for (const QJsonValue& bv : o.blends)
                    if (bv.toObject()["clip"].toString() == k.name) linked = true;
                if (!linked) continue;
                double os = qMax(k.start, o.start), oe = qMin(k.end, o.end);
                if (oe > os) {
                    double x0 = x_of(os), x1 = x_of(oe);
                    p.fillRect(QRectF(x0, r.top(), qMax(1.0, x1 - x0), r.height()), inactive ? QColor(60, 120, 70) : QColor(90, 200, 110));
                }
            }
            p.setPen(classic ? (selected ? QColor(245, 245, 245) : QColor(45, 75, 105)) : (selected ? theme_color("hi").darker(120) : theme_color("border")));
            p.drawRect(r);
            p.save();
            p.setClipRect(r.adjusted(1, 0, -1, 0), Qt::IntersectClip);
            p.setPen(classic ? (inactive ? QColor(90, 90, 90) : Qt::black) : (inactive ? trax_ink(fill).darker(160) : clipInk));
            p.drawText(QRectF(r.left() + 2, r.top(), r.width() / 2 - 2, 9), Qt::AlignLeft | Qt::AlignTop, QString::number(qRound(k.sourceStart)));
            p.drawText(QRectF(r.left() + r.width() / 2, r.top(), r.width() / 2 - 2, 9), Qt::AlignRight | Qt::AlignTop, QString::number(qRound(k.sourceEnd)));
            p.drawText(QRectF(r.left() + 2, r.top() + 7, r.width() - 4, 10), Qt::AlignCenter, k.name);
            p.drawText(QRectF(r.left() + 2, r.top() + 15, r.width() - 4, 9), Qt::AlignCenter, QString::number(qRound(k.scale * 100)) + "%");
            p.drawText(QRectF(r.left() + 2, r.bottom() - 9, r.width() / 2 - 2, 9), Qt::AlignLeft | Qt::AlignBottom, QString::number(qRound(k.start)));
            p.drawText(QRectF(r.left() + r.width() / 2, r.bottom() - 9, r.width() / 2 - 2, 9), Qt::AlignRight | Qt::AlignBottom, QString::number(qRound(k.end)));
            p.restore();
        }
    }

    // Blend links, only where the clips leave a gap; an overlap is the blend itself.
    p.setBrush(Qt::NoBrush);
    for (int ci = 0; ci < chars_.size(); ++ci) {
        if (collapsed(ci)) continue;
        bool any_solo = false;
        for (const TraxClip& x : chars_[ci].clips) any_solo |= x.solo;
        for (int ki = 0; ki < chars_[ci].clips.size(); ++ki) {
            const TraxClip& a = chars_[ci].clips[ki];
            if (!a.groupName.isEmpty() && group_collapsed(ci, a.groupName)) continue;
            for (const QJsonValue& bv : a.blends) {
                QString other = bv.toObject()["clip"].toString();
                for (int kj = 0; kj < chars_[ci].clips.size(); ++kj) {
                    if (chars_[ci].clips[kj].name != other) continue;
                    const TraxClip& b = chars_[ci].clips[kj];
                    if (!b.groupName.isEmpty() && group_collapsed(ci, b.groupName)) continue;
                    if (qMin(a.end, b.end) > qMax(a.start, b.start)) continue;
                    bool a_solo = false, a_mute = false, b_solo = false, b_mute = false;
                    for (const TraxClip& x : chars_[ci].clips) {
                        if (x.track == a.track && x.groupName == a.groupName) {
                            a_solo |= x.solo;
                            a_mute |= x.mute;
                        }
                        if (x.track == b.track && x.groupName == b.groupName) {
                            b_solo |= x.solo;
                            b_mute |= x.mute;
                        }
                    }
                    bool inactive = a_mute || b_mute || (any_solo && (!a_solo || !b_solo));
                    QColor green = inactive ? QColor(60, 120, 70) : QColor(80, 190, 90);
                    QRectF ra = clip_rect(ci, preview(ci, ki)), rb = clip_rect(ci, preview(ci, kj));
                    QPointF pa(ra.left() < rb.left() ? ra.right() : ra.left(), ra.center().y());
                    QPointF pb(rb.left() < ra.left() ? rb.right() : rb.left(), rb.center().y());
                    p.setPen(QPen(green, 1.5));
                    QPainterPath path(pa);
                    double mid = (pa.x() + pb.x()) / 2.0;
                    path.cubicTo(QPointF(mid, pa.y()), QPointF(mid, pb.y()), pb);
                    p.drawPath(path);
                    QPolygonF head;
                    double dx = pa.x() < pb.x() ? -6 : 6;
                    head << pb << QPointF(pb.x() + dx, pb.y() - 4) << QPointF(pb.x() + dx, pb.y() + 4);
                    p.setBrush(green);
                    p.setPen(Qt::NoPen);
                    p.drawPolygon(head);
                    p.setBrush(Qt::NoBrush);
                }
            }
        }
    }

    // The marquee: a faint rectangle while dragging from empty space.
    if (mode_ == Mode::Marquee && !marquee_.isEmpty()) {
        QColor mq = classic ? QColor(255, 255, 255) : marqueeInk;
        mq.setAlpha(120);
        QColor mqf = classic ? QColor(255, 255, 255) : marqueeInk;
        mqf.setAlpha(22);
        p.setPen(QPen(mq, 1));
        p.setBrush(mqf);
        p.drawRect(marquee_);
        p.setBrush(Qt::NoBrush);
    }

    // The multiple selection's box: a white outline, a center dot and two side triangles.
    QRectF box;
    if (selection_box(box)) {
        QPointF c = box.center();
        p.setPen(QPen(selectionInk, 1.2));
        p.setBrush(Qt::NoBrush);
        p.drawRect(box);
        p.setPen(Qt::NoPen);
        p.setBrush(selectionInk);
        QPolygonF left, right;
        left << QPointF(box.left(), c.y()) << QPointF(box.left() - 9, c.y() - 7) << QPointF(box.left() - 9, c.y() + 7);
        right << QPointF(box.right(), c.y()) << QPointF(box.right() + 9, c.y() - 7) << QPointF(box.right() + 9, c.y() + 7);
        p.drawPolygon(left);
        p.drawPolygon(right);
        p.drawEllipse(c, 6, 6);
    }

    p.restore();

    // The playhead.
    double px = x_of(time_);
    p.fillRect(QRectF(px - 1, 0, 2, height()), QColor(220, 60, 60));
}

void TraxCanvas::mousePressEvent(QMouseEvent* e) {
    setFocus();
    press_ = last_ = e->position();
    drag_frames_ = 0;
    drag_tracks_ = 0;
    // A new press always starts with no grabbed clip/sound; every branch that drags something sets its own, so a
    // stale clip index or scale can never affect a Soundtrack trim or a character drag.
    grabbed_ = {-1, -1};
    grabbed_sound_ = -1;
    if (e->button() == Qt::MiddleButton || (e->button() == Qt::LeftButton && (e->modifiers() & Qt::AltModifier))) {
        mode_ = Mode::Pan;
        return;
    }
    if (e->button() == Qt::RightButton) {
        const int sh = sound_at(e->position());
        if (sh >= 0) {
            sel_.clear();
            sel_sound_ = sh;
            sync_selection();
            update();
            emit contextMenuRequested(e->globalPosition().toPoint());
            return;
        }
        QPair<int, int> hit = clip_at(e->position());
        if (hit.first >= 0) {
            sel_sound_ = -1;
            sel_.clear();
            sel_.insert(hit);
            sync_selection();
            update();
            emit contextMenuRequested(e->globalPosition().toPoint());
        }
        return;
    }
    if (e->button() == Qt::LeftButton && e->position().x() < left_w_) {
        // A click on a character header collapses or expands its tracks.
        for (int ci = 0; ci < chars_.size(); ++ci) {
            int hy = header_top(ci);
            if (e->position().y() >= hy && e->position().y() < hy + header_h_) {
                if (collapsed_.contains(ci)) collapsed_.remove(ci);
                else collapsed_.insert(ci);
                update();
                return;
            }
        }
        for (int ci = 0; ci < chars_.size(); ++ci) {
            if (collapsed(ci)) continue;
            // A group's header: only its triangle collapses it; the rest of the header does nothing.
            for (const TraxGroup& g : groups_of(ci)) {
                int gy = group_header_top(ci, g.name);
                if (e->position().y() >= gy && e->position().y() < gy + header_h_) {
                    if (e->position().x() < 14) {
                        QPair<int, QString> key{ci, g.name};
                        if (collapsed_groups_.contains(key)) collapsed_groups_.remove(key);
                        else collapsed_groups_.insert(key);
                        update();
                    }
                    return;
                }
            }
            auto controls = [&](int ty, int t, const QString& group) {
                if (e->position().y() < ty || e->position().y() >= ty + row_h_) return false;
                bool lock = false;
                for (const TraxClip& k : chars_[ci].clips)
                    if (k.track == t && k.groupName == group) lock |= k.lock;
                double x = e->position().x();
                if (x >= 4 && x < 20) set_track_flag(ci, t, group, "lock", !lock);
                else if (x >= 24 && x < 40) solo_track(ci, t, group);
                else if (x >= 44 && x < 60) mute_track(ci, t, group);
                else if (x >= 62 && x < 76) move_track(ci, t, group, -1);
                else if (x >= 78 && x < 94) move_track(ci, t, group, 1);
                return true;
            };
            for (int t = 0; t < tracks_of(ci); ++t)
                if (controls(track_top(ci, t), t, QString())) return;
            for (const TraxGroup& g : groups_of(ci)) {
                if (group_collapsed(ci, g.name)) continue;
                for (int t = g.first; t < g.first + g.tracks; ++t)
                    if (controls(group_track_top(ci, g.name, t), t, g.name)) return;
            }
        }
    }
    if (e->button() == Qt::LeftButton && sel_.size() > 1) {
        QRectF box;
        int h = selection_handle(e->position(), box);
        if (h == 1) {
            mode_ = Mode::Move;
            press_ = last_ = e->position();
            return;
        }
        if (h == 2 || h == 3) {
            QPointF c = box.center();
            scale_pivot_ = h == 2 ? frame_at(box.right()) : frame_at(box.left());
            scale_origin_ = h == 2 ? frame_at(box.left()) : frame_at(box.right());
            scale_factor_ = 1.0;
            mode_ = Mode::GroupScale;
            press_ = last_ = e->position();
            update();
            return;
        }
    }
    QPair<int, int> hit = clip_at(e->position());
    if (hit.first >= 0 && e->button() == Qt::LeftButton) {
        sel_sound_ = -1;
        int corner = sel_.size() > 1 ? 0 : corner_at(hit.first, hit.second, e->position());
        if (corner) {
            sel_.clear();
            sel_.insert(hit);
            sync_selection();
            grabbed_ = hit;
            mode_ = corner == 1 ? Mode::SourceStart : corner == 2 ? Mode::SourceEnd : corner == 3 ? Mode::TimelineStart : Mode::TimelineEnd;
            update();
            return;
        }
        if (e->modifiers() & (Qt::ShiftModifier | Qt::ControlModifier)) {
            if (sel_.contains(hit)) sel_.remove(hit);
            else sel_.insert(hit);
            if (!sel_.contains(hit)) {
                mode_ = Mode::None;
                sync_selection();
                update();
                return;
            }
        } else if (!sel_.contains(hit)) {
            sel_.clear();
            sel_.insert(hit);
        }
        sync_selection();
        grabbed_ = hit;
        mode_ = Mode::Move;
        return;
    }
    if (e->button() == Qt::LeftButton) {
        const int sh = sound_at(e->position());
        if (sh >= 0) {
            sel_.clear();
            sync_selection();
            sel_sound_ = sh;
            grabbed_sound_ = sh;
            const int corner = sound_corner_at(sh, e->position());
            mode_ = corner ? (corner == 1 || corner == 3 ? Mode::SourceStart : Mode::SourceEnd) : Mode::Move;
            update();
            return;
        }
        if (e->position().y() >= soundtrack_top()) {
            sel_.clear();
            sel_sound_ = -1;
            sync_selection();
            mode_ = Mode::None;
            update();
            return;
        }
        // A marquee from empty space: dragging draws a faint rectangle and selects the clips it touches;
        // Shift or Control adds to the selection instead of replacing it.
        marquee_add_ = (e->modifiers() & (Qt::ShiftModifier | Qt::ControlModifier)) != 0;
        if (!marquee_add_) {
            sel_.clear();
            sel_sound_ = -1;
        }
        sync_selection();
        marquee_ = QRectF(press_, press_);
        mode_ = Mode::Marquee;
        update();
    }
}

void TraxCanvas::mouseMoveEvent(QMouseEvent* e) {
    QPointF d = e->position() - last_;
    switch (mode_) {
    case Mode::Pan:
        t0_ -= d.x() / qMax(1e-9, tpp_);
        update();
        emit viewChanged();
        break;
    case Mode::Scrub:
        exec_quiet("currentTime", QJsonObject{{"args", QJsonArray{std::round(frame_at(e->position().x()))}}});
        Host::get()->poke();
        break;
    case Mode::Move: {
        double raw = (e->position().x() - press_.x()) / qMax(1e-9, tpp_);
        double want_f = snap_time_ ? std::round(raw) : raw;
        int want_t = int(std::round((e->position().y() - press_.y()) / row_h_));
        if (grabbed_sound_ >= 0) {
            drag_frames_ = want_f;
            drag_tracks_ = want_t;
            update();
            break;
        }
        if (sel_.size() > 1) {
            // A multiple selection stops at the last valid frame: it may not collide with a clip outside it
            // unless the two are blended.
            if (move_valid(want_f, want_t)) {
                drag_frames_ = want_f;
                drag_tracks_ = want_t;
            }
        } else {
            drag_frames_ = want_f;
            drag_tracks_ = track_delta(want_t);
        }
        update();
        break;
    }
    case Mode::GroupScale: {
        double edge = frame_at(e->position().x());
        if (snap_time_) edge = std::round(edge);
        double denom = scale_origin_ - scale_pivot_;
        double want = qAbs(denom) > 1e-9 ? (edge - scale_pivot_) / denom : 1.0;
        want = qMax(0.05, want);
        if (scale_valid(want, scale_pivot_)) scale_factor_ = want;
        update();
        break;
    }
    case Mode::Marquee:
        marquee_ = QRectF(press_, e->position()).normalized();
        update();
        break;
    case Mode::SourceStart:
    case Mode::SourceEnd: {
        double sc = grabbed_.first >= 0 ? chars_[grabbed_.first].clips[grabbed_.second].scale : 1.0;
        double raw = (e->position().x() - press_.x()) / qMax(1e-9, tpp_ * qMax(1e-6, sc));
        drag_frames_ = snap_time_ ? std::round(raw) : raw;
        update();
        break;
    }
    case Mode::TimelineStart:
    case Mode::TimelineEnd: {
        double raw = (e->position().x() - press_.x()) / qMax(1e-9, tpp_);
        drag_frames_ = snap_time_ ? std::round(raw) : raw;
        update();
        break;
    }
    default: {
        QRectF box;
        int h = sel_.size() > 1 ? selection_handle(e->position(), box) : 0;
        if (h == 1) {
            setCursor(Qt::SizeAllCursor);
        } else if (h == 2 || h == 3) {
            setCursor(Qt::SizeHorCursor);
        } else {
            const int sh = sound_at(e->position());
            QPair<int, int> hit = clip_at(e->position());
            if (sh >= 0) {
                int corner = sound_corner_at(sh, e->position());
                setCursor(corner ? Qt::SizeHorCursor : Qt::SizeAllCursor);
            } else if (hit.first >= 0) {
                int corner = sel_.size() > 1 ? 0 : corner_at(hit.first, hit.second, e->position());
                setCursor(corner ? Qt::SizeHorCursor : Qt::SizeAllCursor);
            } else {
                unsetCursor();
            }
        }
        break;
    }
    }
    last_ = e->position();
}

void TraxCanvas::mouseReleaseEvent(QMouseEvent*) {
    if (mode_ == Mode::Marquee) {
        select_in_rect(marquee_, marquee_add_);
        marquee_ = QRectF();
        marquee_add_ = false;
        mode_ = Mode::None;
        update();
        return;
    }
    bool corner = mode_ == Mode::SourceStart || mode_ == Mode::SourceEnd || mode_ == Mode::TimelineStart || mode_ == Mode::TimelineEnd;
    bool scaled = mode_ == Mode::GroupScale && qAbs(scale_factor_ - 1.0) > 1e-9;
    const bool sound_moved = grabbed_sound_ >= 0 && ((mode_ == Mode::Move && (drag_frames_ != 0 || drag_tracks_ != 0)) || (corner && drag_frames_ != 0));
    if (sound_moved) apply_sound_edit();
    else if ((mode_ == Mode::Move && (drag_frames_ != 0 || drag_tracks_ != 0)) || (corner && drag_frames_ != 0) || scaled) apply_edit();
    mode_ = Mode::None;
    grabbed_ = {-1, -1};
    grabbed_sound_ = -1;
    drag_frames_ = 0;
    drag_tracks_ = 0;
    scale_factor_ = 1;
    update();
}

void TraxCanvas::apply_edit() {
    // Snapshot the edits before running any command: a command refreshes the panel, which replaces chars_ and sel_.
    struct Edit {
        QString path;
        int index;
        double start, sourceStart, sourceEnd, scale;
        int track;
        bool corner;
    };
    QVector<Edit> edits;
    for (const auto& s : sel_) {
        int ci = s.first, ki = s.second;
        if (ci < 0 || ci >= chars_.size() || ki < 0 || ki >= chars_[ci].clips.size()) continue;
        TraxClip k = preview(ci, ki);
        edits.append({chars_[ci].path, chars_[ci].clips[ki].index, k.start, k.sourceStart, k.sourceEnd, k.scale, k.track, mode_ != Mode::Move});
    }
    for (const Edit& e : edits) {
        QJsonObject call{{"args", QJsonArray{e.path}}, {"edit", true}, {"clipIndex", e.index}, {"start", e.start}, {"track", e.track}};
        if (e.corner) {
            call["sourceStart"] = e.sourceStart;
            call["sourceEnd"] = e.sourceEnd;
            call["scale"] = e.scale;
        }
        exec("clipSchedule", call);
    }
    emit edited();
}

void TraxCanvas::wheelEvent(QWheelEvent* e) {
    double x = e->position().x();
    double t = frame_at(x);
    double factor = std::exp(-e->angleDelta().y() / 600.0);
    tpp_ = qMax(0.01, tpp_ * factor);
    t0_ = t - (x - left_w_) / tpp_;
    update();
    emit viewChanged();
}

void TraxCanvas::keyPressEvent(QKeyEvent* e) {
    if (e->key() == Qt::Key_F) {
        frame_all();
    } else if (e->key() == Qt::Key_A) {
        select_all();
    } else if (e->key() == Qt::Key_M && sel_sound_ >= 0) {
        toggle_sound_mute();
    } else if (e->key() == Qt::Key_Delete || e->key() == Qt::Key_Backspace) {
        delete_selected();
    } else {
        QWidget::keyPressEvent(e);
    }
}

void TraxCanvas::resizeEvent(QResizeEvent*) {
    if (!framed_) frame_all();
    emit viewChanged();
}

// ---------------------------------------------------------------------------------------------------------------------

TraxRuler::TraxRuler(TraxCanvas* canvas, QWidget* parent) : QWidget(parent), canvas_(canvas) {
    setObjectName("traxRuler");
    setFixedHeight(22);
    connect(canvas_, &TraxCanvas::viewChanged, this, qOverload<>(&QWidget::update));
}

QSize TraxRuler::sizeHint() const { return QSize(900, 22); }

void TraxRuler::paintEvent(QPaintEvent*) {
    QPainter p(this);
    const bool classic = classic_theme();
    const QColor rulerBg = classic ? QColor(34, 34, 34) : theme_color("chrome");
    const QColor rulerLine = classic ? QColor(18, 18, 18) : theme_color("border");
    const QColor rulerGrid = classic ? QColor(70, 70, 70) : trax_blend(theme_color("chrome"), theme_color("text"), 0.22);
    const QColor rulerText = classic ? QColor(200, 200, 200) : palette().color(QPalette::WindowText);
    p.fillRect(rect(), rulerBg);
    p.setPen(rulerLine);
    p.drawLine(0, 0, width(), 0);
    QFont f = p.font();
    f.setPointSizeF(7.0);
    p.setFont(f);
    int left = canvas_->left_margin();
    double t0 = canvas_->view_t0(), tpp = canvas_->view_tpp();
    int step = 1;
    for (int s : {1, 2, 5, 10, 20, 50, 100, 200, 500, 1000})
        if (s * tpp >= 55) {
            step = s;
            break;
        }
    int first = int(std::floor(t0 / step)) * step;
    for (int fr = first; left + (fr - t0) * tpp < width(); fr += step) {
        double x = left + (fr - t0) * tpp;
        p.setPen(rulerGrid);
        p.drawLine(QPointF(x, 0), QPointF(x, height()));
        p.setPen(rulerText);
        p.drawText(QPointF(x + 2, 14), QString::number(fr));
    }
    double px = left + (canvas_->time() - t0) * tpp;
    p.fillRect(QRectF(px - 1, 0, 2, height()), QColor(220, 60, 60));
}

void TraxRuler::scrub(QPointF p) {
    exec_quiet("currentTime", QJsonObject{{"args", QJsonArray{std::round(canvas_->time_at(p.x()))}}});
    Host::get()->poke();
}

void TraxRuler::mousePressEvent(QMouseEvent* e) {
    if (e->button() == Qt::LeftButton) scrub(e->position());
}

void TraxRuler::mouseMoveEvent(QMouseEvent* e) {
    if (e->buttons() & Qt::LeftButton) scrub(e->position());
}

TraxEditor::TraxEditor(QWidget* parent) : QWidget(parent) {
    auto* l = new QVBoxLayout(this);
    l->setContentsMargins(0, 0, 0, 0);
    l->setSpacing(0);
    // The menus read the panel's data as they open, so the canvas exists first.
    canvas_ = new TraxCanvas(this);
    auto* mb = new QMenuBar(this);
    build_menus(mb);
    l->addWidget(mb);
    auto* bar = new QToolBar(this);
    bar->setIconSize(QSize(20, 20));
    bar->setToolButtonStyle(Qt::ToolButtonIconOnly);
    bar->setMovable(false);
    auto add = [this, bar](const QString& name, const QString& kind, const std::function<void()>& fn, bool enabled = true) {
        QAction* a = bar->addAction(trax_icon(kind, !enabled), name);
        a->setToolTip(enabled ? name : name + ": not implemented yet");
        a->setStatusTip(a->toolTip());
        a->setEnabled(enabled);
        if (enabled) connect(a, &QAction::triggered, this, fn);
    };
    add("Create clip", "create_clip", [this] { create_animation_clip(); });
    add("Create blend", "create_blend", [this] { blend_selected(); });
    add("Get clips", "get_clips", [] {}, false);
    bar->addSeparator();
    add("Frame All", "frame_all", [this] { canvas_->frame_all(); });
    add("Fit selection in all panels", "fit_selection", [this] {
        TraxPick p = canvas_->pick();
        if (p.ok) canvas_->frame_range(p.clip.start, p.clip.end);
    });
    add("Frame playback range", "frame_playback", [this] {
        double a = ask("playbackOptions", QJsonObject{{"query", true}, {"minTime", true}}).toDouble();
        double b = ask("playbackOptions", QJsonObject{{"query", true}, {"maxTime", true}}).toDouble();
        if (b > a) canvas_->frame_range(a, b);
    });
    add("Center at current time", "center_time", [this] { canvas_->center_time(canvas_->time()); });
    bar->addSeparator();
    add("Graph anim curves", "graph", [this] { emit open_editor("graph"); });
    add("Graph weight curves", "weight", [] {}, false);
    bar->addSeparator();
    add("Load selected characters", "load_char", [this] { load_selected_characters(); });
    add("Group", "group", [] {}, false);
    add("Ungroup", "ungroup", [] {}, false);
    add("Trim clip before current time", "trim_before", [this] { canvas_->trim_selected(true); });
    add("Trim clip after current time", "trim_after", [this] { canvas_->trim_selected(false); });
    add("Set a keyframe at the current frame into the clip", "key", [] {}, false);
    add("Delete clip", "delete", [this] { canvas_->delete_selected(); });
    auto* spacer = new QWidget(bar);
    spacer->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Preferred);
    bar->addWidget(spacer);
    add("Graph Editor", "graph_editor", [this] { emit open_editor("graph"); });
    add("Dope Sheet", "dope", [this] { emit open_editor("dope"); });
    add("Time Editor", "time_editor", [] {}, false);
    l->addWidget(bar);
    auto* scroll = new QScrollArea(this);
    scroll->setWidgetResizable(true);
    scroll->setFrameShape(QFrame::NoFrame);
    scroll->setWidget(canvas_);
    l->addWidget(scroll, 1);
    l->addWidget(new TraxRuler(canvas_, this));
    connect(Host::get(), &Host::sceneChanged, this, [this] {
        if (isVisible()) refresh();
    });
    connect(canvas_, &TraxCanvas::edited, this, [this] { refresh(); });
    connect(canvas_, &TraxCanvas::contextMenuRequested, this, [this](QPoint g) {
        QMenu m(this);
        add_clip_actions(&m);
        m.exec(g);
    });
    refresh();
}

void TraxEditor::after_edit() { refresh(); }

void TraxEditor::blend_selected() {
    auto s = canvas_->selection();
    if (s.size() < 2) {
        QMessageBox::information(this, "Blend Clips", "Select two clips on the same character.");
        return;
    }
    const TraxCharacter* c = canvas_->character_at(s[0].first);
    const TraxClip* a = canvas_->clip_at_index(s[0].first, s[0].second);
    const TraxClip* b = canvas_->clip_at_index(s[1].first, s[1].second);
    if (!c || !a || !b || s[0].first != s[1].first) return;
    exec("clipSchedule", QJsonObject{{"args", QJsonArray{c->path}}, {"edit", true}, {"blend", QJsonArray{a->index, b->index}}});
    after_edit();
}

void TraxEditor::match_selected() {
    auto s = canvas_->selection();
    if (s.size() < 2) {
        QMessageBox::information(this, "Match Clips", "Select two clips on the same character.");
        return;
    }
    const TraxCharacter* c = canvas_->character_at(s[0].first);
    const TraxClip* a = canvas_->clip_at_index(s[0].first, s[0].second);
    const TraxClip* b = canvas_->clip_at_index(s[1].first, s[1].second);
    if (!c || !a || !b || s[0].first != s[1].first) return;
    // Line the second clip's start up with the first one's end.
    exec("clipMatching", QJsonObject{{"args", QJsonArray{c->path}}, {"clipSrc", QJsonArray{a->name, a->end}}, {"clipDst", QJsonArray{b->name, b->start}}});
    after_edit();
}

void TraxEditor::create_animation_clip() {
    QString ch = canvas_->current_character();
    if (ch.isEmpty()) return;
    bool ok = false;
    QString n = QInputDialog::getText(this, "Create Animation Clip", "Name:", QLineEdit::Normal, "clip1", &ok);
    if (!ok || n.isEmpty()) return;
    double a = ask("playbackOptions", QJsonObject{{"query", true}, {"minTime", true}}).toDouble();
    double b = ask("playbackOptions", QJsonObject{{"query", true}, {"maxTime", true}}).toDouble();
    if (!(b > a)) {
        a = 1;
        b = 24;
    }
    exec("clip", QJsonObject{{"args", QJsonArray{ch}}, {"name", n}, {"startTime", a}, {"endTime", b}});
    after_edit();
}

void TraxEditor::load_selected_characters() {
    QJsonArray sel = ask("ls", QJsonObject{{"selection", true}}).toArray();
    QJsonArray args;
    for (const TraxCharacter& c : canvas_->characters())
        if (sel.contains(c.name) || sel.contains(c.path)) args.append(c.path);
    if (args.isEmpty()) return;
    exec("currentCharacters", QJsonObject{{"args", args}});
    after_edit();
}

void TraxEditor::build_menus(QMenuBar* mb) {
    QMenu* file = mb->addMenu("File");
    file->addAction("Import Audio...", [this] {
        QString f = QFileDialog::getOpenFileName(this, "Import Audio", QString(), "WAV (*.wav)");
        if (f.isEmpty()) return;
        exec("sound", QJsonObject{{"file", f}});
        after_edit();
    });
    auto import_clip = [this](bool to_characters) {
        ClipFile f;
        if (!ask_clip_file(this, to_characters ? "Import Animation Clip to Characters" : "Import Animation Clip", false, f)) return;
        QJsonObject call{{"args", QJsonArray{f.path}}};
        if (to_characters) call["toCharacters"] = true;
        else if (!canvas_->current_character().isEmpty()) call["character"] = canvas_->current_character();
        exec("clipImport", call);
        after_edit();
    };
    file->addAction("Import Animation Clip...", [import_clip] { import_clip(false); });
    file->addAction("Import Animation Clip to Characters...", [import_clip] { import_clip(true); });
    file->addAction("Export Animation Clip...", [this] {
        // The clips of the selection, all on the same character.
        QVector<QPair<int, int>> picked = canvas_->selection();
        QString path;
        QStringList clips;
        for (const auto& s : picked) {
            if (s.first < 0 || s.first >= canvas_->characters().size()) continue;
            const TraxCharacter& ch = canvas_->characters()[s.first];
            if (s.second < 0 || s.second >= ch.clips.size()) continue;
            if (path.isEmpty()) path = ch.path;
            if (ch.path != path) continue;
            clips << ch.clips[s.second].name;
        }
        if (clips.isEmpty()) {
            TraxPick p = canvas_->pick();
            if (!p.ok) {
                QMessageBox::information(this, "Export Animation Clip", "Select the clip or clips to export first.");
                return;
            }
            path = p.path;
            clips << p.clip.name;
        }
        ClipFile f;
        if (!ask_clip_file(this, "Export Animation Clip", true, f)) return;
        QJsonObject call{{"args", QJsonArray{f.path}}, {"character", path}, {"clips", QJsonArray::fromStringList(clips)}};
        if (f.mode == 1) call["baked"] = true;
        if (f.mode == 2) call["single"] = true;
        exec("clipExport", call);
    });

    QMenu* edit = mb->addMenu("Edit");
    add_clip_actions(edit);
    edit->addSeparator();
    edit->addAction("Paste Clip at Current Time", [this] {
        QString ch = canvas_->current_character();
        if (ch.isEmpty()) return;
        exec("clip", QJsonObject{{"args", QJsonArray{ch}}, {"paste", true}, {"startTime", canvas_->time()}});
        after_edit();
    });
    QMenu* quick = edit->addMenu("Quick Select Sets");
    connect(quick, &QMenu::aboutToShow, this, [this, quick] {
        quick->clear();
        QJsonArray sets = ask("ls", QJsonObject{{"type", "objectSet"}}).toArray();
        for (const QJsonValue& v : sets) {
            QString n = v.toString();
            quick->addAction(n, [this, n] { exec("select", QJsonObject{{"args", QJsonArray{n}}}); });
        }
        if (sets.isEmpty()) quick->addAction("No sets")->setEnabled(false);
    });
    edit->addSeparator();
    edit->addAction("Select All Clips", [this] { canvas_->select_all(); });
    edit->addAction("Deselect All", [this] { canvas_->deselect_all(); });

    QMenu* view = mb->addMenu("View");
    add_view_actions(view);

    QMenu* modify = mb->addMenu("Modify");
    modify->addAction("Match Clips", [this] { match_selected(); });
    modify->addAction("Remove Empty Tracks", [this] {
        QString ch = canvas_->current_character();
        if (ch.isEmpty()) return;
        exec("clipSchedule", QJsonObject{{"args", QJsonArray{ch}}, {"edit", true}, {"removeEmptyTracks", true}});
        after_edit();
    });

    QMenu* create = mb->addMenu("Create");
    add_create_actions(create);

    QMenu* library = mb->addMenu("Library");
    connect(library, &QMenu::aboutToShow, this, [this, library] {
        library->clear();
        add_library_actions(library);
    });

    QMenu* list = mb->addMenu("List");
    connect(list, &QMenu::aboutToShow, this, [this, list] {
        list->clear();
        add_list_actions(list);
    });

    QMenu* help = mb->addMenu("Help");
    help->addAction("Help on Trax", [this] {
        QMessageBox::information(this, "Trax Editor",
            "Drag a clip to move it; the top corner numbers trim the source range, the bottom numbers time-scale.\n"
            "Shift or Ctrl click to select more than one clip, then drag them together.\n"
            "On the Soundtrack, drag a sound to move it in time or to another track, drag its edges to trim it, and press M to mute it.");
    });
}

void TraxEditor::add_clip_actions(QMenu* m) {
    // Sound actions live in one submenu so the top Edit menu has them from startup (when nothing is selected yet)
    // and the context menu does not grow three extra entries every time a Soundtrack clip is picked.
    auto* sound = m->addMenu("Sound");
    QObject::connect(sound, &QMenu::aboutToShow, this, [this, sound] {
        sound->clear();
        const QString sound_name = canvas_->selected_sound_name();
        if (sound_name.isEmpty()) {
            sound->addAction("Select a Soundtrack clip")->setEnabled(false);
            return;
        }
        const bool muted = canvas_->selected_sound_muted();
        sound->addAction(muted ? "Unmute Sound" : "Mute Sound", [this] { canvas_->toggle_sound_mute(); });
        sound->addAction("Delete Sound", [this] { canvas_->delete_selected(); });
        sound->addAction("Select Sound Node", [this, sound_name] { exec("select", QJsonObject{{"args", QJsonArray{sound_name}}, {"replace", true}}); });
    });
    auto* channels = m->addMenu("Clip Channels");
    connect(channels, &QMenu::aboutToShow, this, [this, channels] {
        qDeleteAll(channels->findChildren<QMenu*>(QString(), Qt::FindDirectChildrenOnly));
        channels->clear();
        const TraxPick p = canvas_->pick();
        if (!p.ok) {
            channels->addAction("Select a clip")->setEnabled(false);
            return;
        }
        const QJsonArray selected{QJsonObject{{"character", p.path}, {"clip", p.clip.name}}};
        const auto curves = query("clipAnimCurves", QString::fromUtf8(QJsonDocument(selected).toJson(QJsonDocument::Compact))).toObject();
        const double t = p.clip.sourceStart + (canvas_->time() - p.clip.start) / std::max(std::abs(p.clip.scale), 1e-6);
        for (const auto& object : curves["objects"].toArray()) {
            for (const QJsonValue curve : object.toObject()["curves"].toArray()) {
                const QString id = curve["curve"].toString();
                auto* menu = channels->addMenu(curve["plug"].toString());
                menu->setEnabled(!curve["locked"].toBool());
                const auto keys = curve["keys"].toArray();
                auto set = [this, id, menu](double time, double value, const QString& label) {
                    menu->addAction(label, [this, id, time, value] {
                        bool ok;
                        const double v = QInputDialog::getDouble(this, "Clip Key", QString("Value at source frame %1:").arg(time), value, -1e12, 1e12, 6, &ok);
                        if (!ok) return;
                        exec("clipKeys", QJsonObject{{"curves", QJsonArray{id}}, {"insert", true}, {"time", time}, {"value", v}});
                        after_edit();
                    });
                };
                set(t, ask("getAttr", QJsonObject{{"args", QJsonArray{curve["plug"]}}}).toDouble(), QString("Set Key at %1...").arg(t));
                for (int i = 0; i < keys.size(); ++i) {
                    const auto key = keys.at(i).toArray();
                    const double time = key.at(0).toDouble();
                    set(time, key.at(1).toDouble(), QString("Edit %1 (%2)...").arg(time).arg(key.at(1).toDouble()));
                    menu->addAction(QString("Delete Key at %1").arg(time), [this, id, i] {
                        exec("clipKeys", QJsonObject{{"keys", QJsonArray{QJsonArray{id, i}}}, {"delete", true}});
                        after_edit();
                    });
                }
            }
        }
    });
    m->addAction("Enable Clip", [this] {
        TraxPick p = canvas_->pick();
        if (!p.ok) return;
        exec("clipSchedule", QJsonObject{{"args", QJsonArray{p.path}}, {"edit", true}, {"clipIndex", p.clip.index}, {"enable", true}});
        after_edit();
    });
    m->addAction("Disable Clip", [this] {
        TraxPick p = canvas_->pick();
        if (!p.ok) return;
        exec("clipSchedule", QJsonObject{{"args", QJsonArray{p.path}}, {"edit", true}, {"clipIndex", p.clip.index}, {"enable", false}});
        after_edit();
    });
    m->addAction("Make Clip Relative", [this] {
        TraxPick p = canvas_->pick();
        if (!p.ok) return;
        exec("clipSchedule", QJsonObject{{"args", QJsonArray{p.path}}, {"edit", true}, {"clipIndex", p.clip.index}, {"allRelative", true}});
        after_edit();
    });
    m->addAction("Make Clip Absolute", [this] {
        TraxPick p = canvas_->pick();
        if (!p.ok) return;
        exec("clipSchedule", QJsonObject{{"args", QJsonArray{p.path}}, {"edit", true}, {"clipIndex", p.clip.index}, {"allAbsolute", true}});
        after_edit();
    });
    m->addAction("Group", [this] {
        // Each character's selected clips, under a new sibling group of its own.
        struct Work {
            QString path, name;
            QVector<int> clips;
            QSet<QString> names;
            int next = 0;
        };
        QVector<Work> work;
        for (const auto& s : canvas_->selection()) {
            if (s.first < 0 || s.first >= canvas_->characters().size()) continue;
            const TraxCharacter& ch = canvas_->characters()[s.first];
            if (s.second < 0 || s.second >= ch.clips.size()) continue;
            int w = -1;
            for (int i = 0; i < work.size(); ++i)
                if (work[i].path == ch.path) w = i;
            if (w < 0) {
                Work x;
                x.path = ch.path;
                x.name = ch.name;
                for (const TraxClip& k : ch.clips) {
                    if (k.groupName.isEmpty()) continue;
                    x.names.insert(k.groupName);
                    x.next = qMax(x.next, k.groupIndex + 1);
                }
                work.append(x);
                w = work.size() - 1;
            }
            work[w].clips.append(ch.clips[s.second].index);
        }
        for (const Work& x : work) {
            if (x.clips.isEmpty()) continue;
            QString base = x.name + "_Group";
            QString name = base;
            int n = 1;
            while (x.names.contains(name)) name = base + QString::number(n++);
            for (int idx : x.clips)
                exec("clipSchedule", QJsonObject{{"args", QJsonArray{x.path}}, {"edit", true}, {"clipIndex", idx}, {"groupName", name}, {"groupIndex", x.next}});
        }
        after_edit();
    });
    m->addAction("Ungroup", [this] {
        QVector<QPair<QString, int>> clips;
        for (const auto& s : canvas_->selection()) {
            if (s.first < 0 || s.first >= canvas_->characters().size()) continue;
            const TraxCharacter& ch = canvas_->characters()[s.first];
            if (s.second < 0 || s.second >= ch.clips.size()) continue;
            if (!ch.clips[s.second].groupName.isEmpty()) clips.append({ch.path, ch.clips[s.second].index});
        }
        for (const auto& c : clips)
            exec("clipSchedule", QJsonObject{{"args", QJsonArray{c.first}}, {"edit", true}, {"clipIndex", c.second}, {"groupName", ""}});
        after_edit();
    });
    m->addSeparator();
    m->addAction("Cut Clip", [this] {
        TraxPick p = canvas_->pick();
        if (!p.ok) return;
        exec("clip", QJsonObject{{"name", p.clip.name}, {"copy", true}});
        exec("clip", QJsonObject{{"args", QJsonArray{p.path}}, {"name", p.clip.name}, {"remove", true}});
        after_edit();
    });
    m->addAction("Copy Clip", [this] {
        TraxPick p = canvas_->pick();
        if (!p.ok) return;
        exec("clip", QJsonObject{{"name", p.clip.name}, {"copy", true}});
    });
    m->addAction("Split Clip at Current Time", [this] {
        TraxPick p = canvas_->pick();
        if (!p.ok) return;
        exec("clip", QJsonObject{{"name", p.clip.name}, {"split", canvas_->time()}});
        after_edit();
    });
    m->addAction("Duplicate Clip", [this] {
        TraxPick p = canvas_->pick();
        if (!p.ok) return;
        exec("clip", QJsonObject{{"args", QJsonArray{p.path}}, {"name", p.clip.name}, {"duplicate", true}, {"startTime", canvas_->time()}});
        after_edit();
    });
    m->addAction("Blend Selected Clips", [this] { blend_selected(); });
    m->addAction("Match Selected Clips", [this] { match_selected(); });
    m->addSeparator();
    m->addAction("Trim Before Current Time", [this] { canvas_->trim_selected(true); });
    m->addAction("Trim After Current Time", [this] { canvas_->trim_selected(false); });
    m->addSeparator();
    m->addAction("Select Character Set Members", [this] {
        TraxPick p = canvas_->pick();
        if (!p.ok) return;
        exec("select", QJsonObject{{"args", QJsonArray{p.path}}});
    });
    m->addAction("Select Source Clip", [this] {
        TraxPick p = canvas_->pick();
        if (!p.ok) return;
        QMessageBox::information(this, "Source Clip", p.clip.source);
    });
}

void TraxEditor::add_view_actions(QMenu* m) {
    m->addAction("Frame All", [this] { canvas_->frame_all(); });
    m->addAction("Frame Selection", [this] {
        TraxPick p = canvas_->pick();
        if (p.ok) canvas_->frame_range(p.clip.start, p.clip.end);
    });
    m->addAction("Frame Playback Range", [this] {
        double a = ask("playbackOptions", QJsonObject{{"query", true}, {"minTime", true}}).toDouble();
        double b = ask("playbackOptions", QJsonObject{{"query", true}, {"maxTime", true}}).toDouble();
        if (b > a) canvas_->frame_range(a, b);
    });
    m->addAction("Center Current Time", [this] { canvas_->center_time(canvas_->time()); });
    m->addAction("Frame All Scene Clips", [this] { canvas_->frame_all(); });
    m->addSeparator();
    m->addAction("Graph Anim Curves", [this] { emit open_editor("graph"); });
    m->addSeparator();
    QJsonValue snap = ask("optionVar", QJsonObject{{"args", QJsonArray{"clipEditorSnapTime"}}, {"query", true}});
    QAction* snap_action = m->addAction("Snap Time");
    snap_action->setCheckable(true);
    snap_action->setChecked(snap.isNull() ? true : snap.toBool());
    connect(snap_action, &QAction::toggled, this, [this](bool on) {
        exec("optionVar", QJsonObject{{"intValue", QJsonArray{"clipEditorSnapTime", on ? 1 : 0}}});
        canvas_->set_snap_time(on);
    });
    QMenu* style = m->addMenu("Clip Style");
    style->addAction("Absolute", [this] { exec("optionVar", QJsonObject{{"stringValue", QJsonArray{"clipEditorClipStyle", "absolute"}}}); });
    style->addAction("Relative", [this] { exec("optionVar", QJsonObject{{"stringValue", QJsonArray{"clipEditorClipStyle", "relative"}}}); });
    QMenu* height = m->addMenu("Track Height");
    for (auto [label, h] : {std::pair{"Small", 18}, {"Medium", 26}, {"Large", 40}}) {
        height->addAction(label, [this, h = h] {
            exec("optionVar", QJsonObject{{"intValue", QJsonArray{"clipEdTrackHeight", h}}});
            canvas_->set_row_height(h);
        });
    }
}

void TraxEditor::add_create_actions(QMenu* m) {
    m->addAction("Animation Clip...", [this] { create_animation_clip(); });
    m->addAction("Cache Clip...", [this] {
        const auto nodes = ask("ls", QJsonObject{{"selection", true}, {"long", true}}).toArray();
        if (nodes.size() != 1) {
            QMessageBox::information(this, "Cache Clip", "Select one cache node or its object.");
            return;
        }
        bool ok;
        const QString name = QInputDialog::getText(this, "Create Cache Clip", "Name:", QLineEdit::Normal, "cacheClip1", &ok);
        if (!ok || name.trimmed().isEmpty()) return;
        exec("clip", QJsonObject{{"cache", nodes.first()}, {"name", name.trimmed()}});
        after_edit();
    });
    m->addAction("Pose...", [this] {
        QString ch = canvas_->current_character();
        if (ch.isEmpty()) return;
        bool ok = false;
        QString n = QInputDialog::getText(this, "Create Pose", "Name:", QLineEdit::Normal, "pose1", &ok);
        if (!ok || n.isEmpty()) return;
        exec("pose", QJsonObject{{"args", QJsonArray{ch}}, {"name", n}});
        after_edit();
    });
    m->addAction("Blend Selected Clips", [this] { blend_selected(); });
    m->addAction("Character Set...", [this] {
        bool ok = false;
        QString n = QInputDialog::getText(this, "Create Character Set", "Name:", QLineEdit::Normal, "character1", &ok);
        if (!ok || n.trimmed().isEmpty()) return;
        exec_quiet("optionVar", QJsonObject{{"stringValue", QJsonArray{"createCharacterName", n.trimmed()}}});
        mel("performCreateCharacter 0;");
        after_edit();
    });
    m->addAction("Quick Select Set...", [this] {
        bool ok = false;
        QString n = QInputDialog::getText(this, "Create Quick Select Set", "Name:", QLineEdit::Normal, "set1", &ok);
        if (!ok || n.isEmpty()) return;
        exec("sets", QJsonObject{{"name", n}});
        after_edit();
    });
}

void TraxEditor::add_library_actions(QMenu* m) {
    QString ch = canvas_->current_character();
    if (ch.isEmpty()) {
        m->addAction("No character")->setEnabled(false);
        return;
    }
    QMenu* clips = m->addMenu("Insert Clip");
    for (const QString& s : canvas_->current_sources()) {
        clips->addAction(s, [this, s, ch] {
            exec("clipSchedule", QJsonObject{{"args", QJsonArray{ch}}, {"edit", true}, {"instance", s}, {"name", s}, {"start", canvas_->time()}, {"track", 0}});
            after_edit();
        });
    }
    if (canvas_->current_sources().isEmpty()) clips->addAction("No source clips")->setEnabled(false);
    QMenu* poses = m->addMenu("Insert Pose");
    QJsonArray ps = ask("pose", QJsonObject{{"args", QJsonArray{ch}}, {"query", true}}).toArray();
    for (const QJsonValue& p : ps) {
        QString n = p.toString();
        poses->addAction(n, [this, n, ch] {
            exec("pose", QJsonObject{{"args", QJsonArray{ch}}, {"name", n}, {"apply", true}});
        });
    }
    if (ps.isEmpty()) poses->addAction("No poses")->setEnabled(false);
}

void TraxEditor::add_list_actions(QMenu* m) {
    QMenu* load = m->addMenu("Load Character");
    QMenu* add = m->addMenu("Add Character");
    for (const TraxCharacter& c : canvas_->characters()) {
        load->addAction(c.name, [this, c] {
            exec("currentCharacters", QJsonObject{{"args", QJsonArray{c.path}}});
            after_edit();
        });
        add->addAction(c.name, [this, c] {
            QJsonArray args = ask("currentCharacters", QJsonObject{{"query", true}}).toArray();
            args.append(c.path);
            exec("currentCharacters", QJsonObject{{"args", args}});
            after_edit();
        });
    }
    if (canvas_->characters().isEmpty()) {
        load->addAction("No characters")->setEnabled(false);
        add->addAction("No characters")->setEnabled(false);
    }
    m->addAction("Auto Load Selected Characters", [this] {
        bool on = ask("optionVar", QJsonObject{{"args", QJsonArray{"traxAutoLoad"}}, {"query", true}}).toBool();
        exec("optionVar", QJsonObject{{"intValue", QJsonArray{"traxAutoLoad", on ? 0 : 1}}});
    });
}

void TraxEditor::refresh() {
    QJsonObject r = query("trax").toObject();
    QVector<TraxCharacter> chars;
    for (const QJsonValue& cv : r["characters"].toArray()) {
        QJsonObject co = cv.toObject();
        TraxCharacter c;
        c.name = co["name"].toString();
        c.path = co["path"].toString();
        c.current = co["current"].toBool();
        for (const QJsonValue& sv : co["sources"].toArray()) c.sources << sv.toString();
        for (const QJsonValue& kv : co["clips"].toArray()) {
            QJsonObject ko = kv.toObject();
            TraxClip k;
            k.name = ko["name"].toString();
            k.source = ko["source"].toString();
            k.index = ko["index"].toInt();
            k.track = ko["track"].toInt();
            k.start = ko["start"].toDouble();
            k.end = ko["end"].toDouble();
            k.sourceStart = ko["sourceStart"].toDouble();
            k.sourceEnd = ko["sourceEnd"].toDouble();
            k.scale = ko["scale"].toDouble();
            k.weight = ko["weight"].toDouble();
            k.preCycle = ko["preCycle"].toDouble();
            k.postCycle = ko["postCycle"].toDouble();
            k.enabled = ko["enabled"].toBool();
            k.mute = ko["mute"].toBool();
            k.solo = ko["solo"].toBool();
            k.lock = ko["lock"].toBool();
            k.relative = ko["relative"].toBool();
            k.groupName = ko["groupName"].toString();
            k.groupIndex = ko["groupIndex"].toInt();
            k.blends = ko["blends"].toArray();
            c.clips.append(k);
        }
        chars.append(c);
    }
    int h = r["trackHeight"].toInt();
    if (h > 0) canvas_->set_row_height(h);
    canvas_->set_snap_time(r["snapTime"].toBool());
    QVector<TraxSound> sounds;
    for (const QJsonValue& sv : r["sounds"].toArray()) {
        QJsonObject so = sv.toObject();
        TraxSound s;
        s.name = so["name"].toString();
        s.file = so["file"].toString();
        s.start = so["start"].toDouble();
        s.end = so["end"].toDouble();
        s.offset = so.contains("offset") ? so["offset"].toDouble() : s.start;
        s.total = so["total"].toDouble();
        s.track = qBound(0, so["track"].toInt(), kMaxSoundTrack);
        s.sourceStart = so["sourceStart"].toDouble();
        s.sourceEnd = so["sourceEnd"].toDouble();
        s.mute = so["mute"].toBool();
        sounds.append(s);
    }
    canvas_->set_data(chars, sounds, r["time"].toDouble(), r["fps"].toDouble());
}

void TraxEditor::handle(const QString& name, const QString& payload) {
    if (name == "TraxFrameAll") {
        canvas_->frame_all();
    } else if (name == "TraxFrameRange") {
        QStringList p = payload.split('|');
        if (p.size() >= 2) canvas_->frame_range(p[0].toDouble(), p[1].toDouble());
    } else if (name == "TraxSelectClip") {
        canvas_->select_clip(payload);
    } else if (name == "TraxHighlightClip") {
        canvas_->highlight_clip(payload);
    } else if (name == "TraxDeselectAll") {
        canvas_->deselect_all();
    }
}

} // namespace az
