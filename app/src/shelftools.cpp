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
#include <QTreeWidget>
#include <QVBoxLayout>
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
// The Type window: the selected type or SVG mesh, followed as it is edited here.

QWidget* type_window(QWidget* parent) {
    auto* win = shell(parent, "Type", 340, 360);
    win->setObjectName("typeMesh");
    auto* v = new QVBoxLayout(win);
    auto* which = new QLabel(win);
    v->addWidget(which);
    auto* letters = new QWidget(win);
    auto* lv = new QVBoxLayout(letters);
    lv->setContentsMargins(0, 0, 0, 0);
    auto* text = new QPlainTextEdit(letters);
    text->setMaximumHeight(90);
    lv->addWidget(text);
    auto* lf = new QFormLayout();
    auto* font = new QFontComboBox(letters);
    font->setFontFilters(QFontComboBox::ScalableFonts);
    lf->addRow("Font:", font);
    auto* style = new QComboBox(letters);
    lf->addRow("Style:", style);
    auto* align = new QComboBox(letters);
    align->addItem("Left", "left");
    align->addItem("Centre", "center");
    align->addItem("Right", "right");
    lf->addRow("Alignment:", align);
    lv->addLayout(lf);
    v->addWidget(letters);
    auto* drawing = new QWidget(win);
    auto* df = new QHBoxLayout(drawing);
    df->setContentsMargins(0, 0, 0, 0);
    auto* file = new QLineEdit(drawing);
    auto* browse = new QPushButton("Browse...", drawing);
    auto* again = new QPushButton("Reload", drawing);
    df->addWidget(new QLabel("SVG File:", drawing));
    df->addWidget(file, 1);
    df->addWidget(browse);
    df->addWidget(again);
    v->addWidget(drawing);
    auto* both = new QWidget(win);
    auto* form = new QFormLayout(both);
    form->setContentsMargins(0, 0, 0, 0);
    auto number = [both, form](const QString& label, double lo) {
        auto* s = new QDoubleSpinBox(both);
        s->setRange(lo, 10000);
        s->setDecimals(3);
        s->setKeyboardTracking(false);
        form->addRow(label, s);
        return s;
    };
    auto* size = number("Size:", 0.001);
    auto* depth = number("Extrude Distance:", -10000);
    auto* steps = new QSpinBox(both);
    steps->setRange(1, 64);
    steps->setKeyboardTracking(false);
    form->addRow("Curve Resolution:", steps);
    v->addWidget(both);
    v->addStretch(1);
    auto* row = new QHBoxLayout();
    row->addStretch(1);
    auto* fresh = new QPushButton("New Type", win);
    auto* shut = new QPushButton("Close", win);
    row->addWidget(fresh);
    row->addWidget(shut);
    v->addLayout(row);

    // The node shown: the selected mesh's, or the last one's while something else is selected.
    auto node = std::make_shared<QString>();
    auto fill = [=] {
        QJsonObject o = ask("aztekType", QJsonObject{{"query", true}}).toObject();
        if (o.isEmpty() && !node->isEmpty() && ask("objExists", QJsonObject{{"args", QJsonArray{*node}}}).toVariant().toBool())
            o = ask("aztekType", QJsonObject{{"query", true}, {"args", QJsonArray{*node}}}).toObject();
        *node = o["node"].toString();
        const bool svg = o.contains("svg");
        which->setText(node->isEmpty() ? QString("Select a type or SVG mesh.") : *node);
        letters->setVisible(!svg);
        drawing->setVisible(svg);
        letters->setEnabled(!node->isEmpty());
        both->setEnabled(!node->isEmpty());
        if (node->isEmpty()) return;
        const QSignalBlocker b1(text), b2(font), b3(style), b4(align), b5(size), b6(depth), b7(steps);
        if (svg) {
            if (!file->hasFocus()) file->setText(o["svg"].toString());
        } else {
            if (text->toPlainText() != o["text"].toString()) text->setPlainText(o["text"].toString());
            const QString name = o["font"].toString();
            if (font->currentFont().family() != name) font->setCurrentFont(QFont(name));
            if (style->property("font").toString() != name || style->count() == 0) {
                style->clear();
                for (const QJsonValue& x : ask("aztekType", QJsonObject{{"query", true}, {"styles", true}, {"font", name}}).toArray()) style->addItem(x.toString());
                style->setProperty("font", name);
            }
            if (style->findText(o["style"].toString()) < 0) style->addItem(o["style"].toString());
            style->setCurrentText(o["style"].toString());
            align->setCurrentIndex(std::max(0, align->findData(o["alignment"].toString())));
        }
        size->setValue(o["size"].toDouble());
        depth->setValue(o["depth"].toDouble());
        steps->setValue(o["curveResolution"].toInt());
    };
    auto set = [node](const QString& flag, const QJsonValue& x) {
        if (!node->isEmpty()) exec("aztekType", QJsonObject{{"args", QJsonArray{*node}}, {"edit", true}, {flag, x}});
    };
    // The text goes to the node once the typing pauses.
    auto* wait = new QTimer(win);
    wait->setSingleShot(true);
    wait->setInterval(200);
    QObject::connect(text, &QPlainTextEdit::textChanged, wait, [wait] { wait->start(); });
    QObject::connect(wait, &QTimer::timeout, win, [=] { set("text", text->toPlainText()); });
    QObject::connect(font, &QFontComboBox::currentFontChanged, win, [=](const QFont& f) {
        // A style the new font has too stays; if not, its plain one.
        const QJsonArray has = ask("aztekType", QJsonObject{{"query", true}, {"styles", true}, {"font", f.family()}}).toArray();
        const QString now = style->currentText();
        if (node->isEmpty()) return;
        exec("aztekType", QJsonObject{{"args", QJsonArray{*node}}, {"edit", true}, {"font", f.family()}, {"style", has.contains(now) || has.isEmpty() ? now : has.at(0).toString()}});
    });
    QObject::connect(style, &QComboBox::currentTextChanged, win, [set](const QString& x) { set("style", x); });
    QObject::connect(align, &QComboBox::currentIndexChanged, win, [=] { set("alignment", align->currentData().toString()); });
    QObject::connect(size, &QDoubleSpinBox::valueChanged, win, [set](double x) { set("size", x); });
    QObject::connect(depth, &QDoubleSpinBox::valueChanged, win, [set](double x) { set("depth", x); });
    QObject::connect(steps, &QSpinBox::valueChanged, win, [set](int x) { set("curveResolution", x); });
    QObject::connect(file, &QLineEdit::editingFinished, win, [=] { set("svg", file->text()); });
    QObject::connect(again, &QPushButton::clicked, win, [=] { set("svg", file->text()); });
    QObject::connect(browse, &QPushButton::clicked, win, [=] {
        const QString f = QFileDialog::getOpenFileName(win, "SVG", file->text(), "SVG (*.svg)");
        if (f.isEmpty()) return;
        file->setText(f);
        set("svg", f);
    });
    QObject::connect(fresh, &QPushButton::clicked, win, [] { exec("aztekType"); });
    QObject::connect(shut, &QPushButton::clicked, win, &QWidget::close);
    fill();
    keep_up(win, [=] {
        if (!wait->isActive()) fill();
    });
    return win;
}

QList<double> numbers(const QString& s) {
    static const QRegularExpression re("[+-]?(?:\\d+\\.?\\d*|\\.\\d+)(?:[eE][+-]?\\d+)?");
    QList<double> out;
    for (auto it = re.globalMatch(s); it.hasNext();) out << it.next().captured().toDouble();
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
// The Content Browser: the project's files and the examples. Double-click brings one into the scene. A file with a
// picture of the same name beside it shows it. Opened for the base meshes, it starts in their folder.

QWidget* content_browser(QWidget* parent, bool base_meshes) {
    auto* win = shell(parent, "Content Browser", 760, 460);
    win->setObjectName(base_meshes ? "baseMeshes" : "contentBrowser");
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
    list->setIconSize({128, 128});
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
        bool pictures = false;
        while (files.hasNext() && list->count() < 2000) {
            const QFileInfo f(files.next());
            if (!f.fileName().contains(words, Qt::CaseInsensitive)) continue;
            auto* it = new QListWidgetItem(f.fileName(), list);
            it->setData(Qt::UserRole, f.absoluteFilePath());
            it->setToolTip(f.absoluteFilePath());
            const QString picture = f.absolutePath() + "/" + f.completeBaseName() + ".png";
            if (!QFileInfo::exists(picture)) continue;
            it->setIcon(QIcon(picture));
            pictures = true;
        }
        list->sortItems();
        // Side by side when there are pictures, one below the other when there are only names.
        list->setViewMode(pictures ? QListView::IconMode : QListView::ListMode);
        list->setMovement(QListView::Static);
        list->setResizeMode(QListView::Adjust);
        list->setGridSize(pictures ? QSize(150, 160) : QSize());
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
    if (base_meshes && !examples_folder().isEmpty())
        for (int i = 0; QTreeWidgetItem* it = tree->topLevelItem(0)->child(i); ++i)
            if (it->text(0) == "base_meshes") {
                tree->setCurrentItem(it);
                read_files();
            }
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
    if (id == "contentBrowser") return content_browser(parent, false);
    if (id == "baseMeshes") return content_browser(parent, true);
    return nullptr;
}

void create_svg_mesh(QWidget* parent) {
    const QString file = QFileDialog::getOpenFileName(parent, "SVG", QString(), "SVG (*.svg)");
    if (file.isEmpty()) return;
    exec("aztekType", QJsonObject{{"svg", file}});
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
