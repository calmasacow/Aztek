// Windows > Relationship Editors: one window for every kind, as the reference's: the containers on the left (display
// layers, sets, deformer sets, shading groups, character sets, lights or objects for light linking), the objects on
// the right with the left one's members highlighted. Clicking an object on the right puts it in or takes it out.
// Character Sets mode has its own panes: character sets with search and List/Edit/Show menus on the left, and the
// Objects tree with circle (attributes) and square (DAG hierarchy and set members) expanders on the right.

#include <QAbstractButton>
#include <QAction>
#include <QActionGroup>
#include <QBrush>
#include <QButtonGroup>
#include <QCheckBox>
#include <QComboBox>
#include <QDialog>
#include <QFormLayout>
#include <QFrame>
#include <QGroupBox>
#include <QHBoxLayout>
#include <QHash>
#include <QInputDialog>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QLabel>
#include <QLineEdit>
#include <QListWidget>
#include <QMenu>
#include <QMenuBar>
#include <QMessageBox>
#include <QMouseEvent>
#include <QPainter>
#include <QPixmap>
#include <QPointer>
#include <QPushButton>
#include <QRadioButton>
#include <QRegularExpression>
#include <QSet>
#include <QSignalBlocker>
#include <QTimer>
#include <QToolButton>
#include <QTreeWidget>
#include <QVBoxLayout>

#include "host.h"
#include "icons.h"
#include "themes.h"
#include "widgets.h"

namespace az {

namespace {

enum class RowInk { Normal, Attribute, ComponentR, ComponentG, ComponentB, SetAttribute, LockedAttribute };

struct Kind {
    const char* id;
    const char* label;
    const char* left;
    const char* right;
};

const Kind kKinds[] = {
    {"displayLayers", "Display Layers", "Layers", "Objects"},
    {"sets", "Sets", "Sets", "Objects"},
    {"deformerSets", "Deformer Sets", "Deformer Sets", "Objects"},
    {"shadingGroups", "Shading Groups", "Shading Groups", "Objects"},
    {"characters", "Character Sets", "Character Sets", "Objects"},
    {"lightCentric", "Light Linking (Light Centric)", "Light Sources", "Illuminated Objects"},
    {"objectCentric", "Light Linking (Object Centric)", "Illuminated Objects", "Light Sources"},
};

QStringList strings(const QJsonValue& v) {
    QStringList out;
    if (v.isString()) out << v.toString();
    for (const QJsonValue& x : v.toArray()) out << x.toString();
    return out;
}

QStringList ls(const QJsonObject& flags, const QStringList& args = {}) {
    QJsonObject call = flags;
    if (!args.isEmpty()) call["args"] = QJsonArray::fromStringList(args);
    return strings(ask("ls", call));
}

// Long names of the transforms above these shapes.
QStringList parents_of(const QStringList& shapes) {
    QStringList out;
    for (const QString& s : shapes) {
        for (const QString& p : strings(ask("listRelatives", QJsonObject{{"args", QJsonArray{s}}, {"parent", true}, {"fullPath", true}})))
            if (!out.contains(p)) out << p;
    }
    return out;
}

QString leaf(const QString& path) {
    return path.section('|', -1);
}

QString long_node(const QString& name) {
    if (name.isEmpty()) return name;
    const QStringList l = ls(QJsonObject{{"long", true}}, {name});
    return l.isEmpty() ? name : l.first();
}

QString node_type_of(const QString& path) {
    return ask("nodeType", QJsonObject{{"args", QJsonArray{path}}}).toString();
}

QString canonical_channel(const QString& plug) {
    const int dot = plug.lastIndexOf('.');
    if (dot <= 0) return long_node(plug);
    return long_node(plug.left(dot)) + "." + plug.mid(dot + 1);
}

bool matches_search(const QString& text, const QString& pattern) {
    if (pattern.isEmpty()) return true;
    if (pattern.contains('*') || pattern.contains('?')) {
        const QRegularExpression re(QRegularExpression::wildcardToRegularExpression(pattern), QRegularExpression::CaseInsensitiveOption);
        return re.match(text).hasMatch();
    }
    return text.contains(pattern, Qt::CaseInsensitive);
}

bool is_deformer_type(const QString& t) {
    return t.contains("deform", Qt::CaseInsensitive) || t == "skinCluster" || t == "blendShape" || t == "cluster" || t == "lattice" ||
           t == "baseLattice" || t == "wrap" || t == "shrinkWrap" || t == "sculpt" || t == "nonLinear" || t == "deltaMush" ||
           t == "tension" || t == "jiggle" || t == "softMod" || t == "wire";
}

bool is_set_node(const QString& path) {
    const QString type = node_type_of(path);
    return type == "objectSet" || type == "character" || type == "displayLayer" || type == "shadingEngine" || type == "partition" || type.endsWith("Set");
}

RowInk attribute_ink(const QString& attr, bool set_owner, bool locked) {
    if (locked) return RowInk::LockedAttribute;
    if (!attr.isEmpty()) {
        const QChar tail = attr.back();
        if (tail == 'X' || tail == 'R') return RowInk::ComponentR;
        if (tail == 'Y' || tail == 'G') return RowInk::ComponentG;
        if (tail == 'Z' || tail == 'B') return RowInk::ComponentB;
    }
    return set_owner ? RowInk::SetAttribute : RowInk::Attribute;
}

QIcon outliner_row_icon(const QString& name, qreal dpr) {
    if (name.isEmpty()) return {};
    static QHash<QString, QIcon> cache;
    const QString key = name + QLatin1Char('@') + QString::number(dpr);
    auto it = cache.find(key);
    if (it != cache.end()) return *it;
    const QIcon made = outlined_icon(icon(name, 16), dpr);
    cache.insert(key, made);
    return made;
}

bool is_deformer_set(const QString& set) {
    return !strings(ask("listConnections", QJsonObject{{"args", QJsonArray{set + ".usedBy"}}})).isEmpty();
}

// A round or square button with a plus (or minus when open) inside it: the Objects panel's two expanders.
class ExpanderButton : public QToolButton {
public:
    ExpanderButton(bool circle, bool expanded, const QString& tip, QWidget* parent = nullptr)
        : QToolButton(parent), circle_(circle), expanded_(expanded) {
        setObjectName(circle_ ? "relCircleExpander" : "relSquareExpander");
        setFixedSize(16, 16);
        setAutoRaise(true);
        setFocusPolicy(Qt::NoFocus);
        setCursor(Qt::PointingHandCursor);
        setToolTip(tip);
        setAccessibleName(tip);
        setAttribute(Qt::WA_TranslucentBackground, true);
    }
    void setExpanded(bool on) {
        expanded_ = on;
        update();
    }
    QSize sizeHint() const override { return QSize(16, 16); }

protected:
    void paintEvent(QPaintEvent*) override {
        QPainter p(this);
        p.setRenderHint(QPainter::Antialiasing, true);
        const QColor ink = isEnabled() ? palette().color(QPalette::ButtonText) : palette().color(QPalette::Disabled, QPalette::ButtonText);
        p.setPen(QPen(ink, 1.2));
        p.setBrush(Qt::NoBrush);
        const QRectF r(2.0, 2.0, 12.0, 12.0);
        if (circle_) p.drawEllipse(r);
        else p.drawRoundedRect(r, 1.5, 1.5);
        p.setPen(QPen(ink, 1.6, Qt::SolidLine, Qt::RoundCap));
        p.drawLine(QPointF(5.5, 8.0), QPointF(10.5, 8.0));
        if (!expanded_) p.drawLine(QPointF(8.0, 5.5), QPointF(8.0, 10.5));
    }

private:
    bool circle_;
    bool expanded_;
};

// One Objects row: its two expanders, its Outliner icon and its label.
class CharacterRowWidget : public QWidget {
public:
    CharacterRowWidget(bool hasCircle, bool circleOpen, bool hasSquare, bool squareOpen, const QString& text, bool member,
                       const QString& circleTip, const QString& squareTip, const QString& iconName = QString(),
                       RowInk ink = RowInk::Normal, QWidget* parent = nullptr)
        : QWidget(parent), member_(member), ink_(ink) {
        setAttribute(Qt::WA_TranslucentBackground, true);
        auto* h = new QHBoxLayout(this);
        h->setContentsMargins(0, 0, 0, 0);
        h->setSpacing(2);
        if (hasCircle) {
            circle = new ExpanderButton(true, circleOpen, circleTip, this);
            h->addWidget(circle);
        } else {
            auto* pad = new QWidget(this);
            pad->setFixedSize(16, 16);
            h->addWidget(pad);
        }
        if (hasSquare) {
            square = new ExpanderButton(false, squareOpen, squareTip, this);
            h->addWidget(square);
        } else {
            auto* pad = new QWidget(this);
            pad->setFixedSize(16, 16);
            h->addWidget(pad);
        }
        auto* icon = new QLabel(this);
        icon->setFixedSize(16, 16);
        icon->setAlignment(Qt::AlignCenter);
        icon->setAttribute(Qt::WA_TransparentForMouseEvents, true);
        if (!iconName.isEmpty()) icon->setPixmap(outliner_row_icon(iconName, devicePixelRatioF()).pixmap(QSize(16, 16)));
        h->addWidget(icon);
        label_ = new QLabel(text, this);
        label_->setToolTip(text);
        label_->setAttribute(Qt::WA_TransparentForMouseEvents, true);
        h->addWidget(label_, 1);
        setMinimumHeight(20);
        update_colors();
    }
    void set_member(bool m) {
        if (member_ == m) return;
        member_ = m;
        update_colors();
    }
    void set_selected(bool s) {
        if (selected_ == s) return;
        selected_ = s;
        update_colors();
        update();
    }
    std::function<void()> onActivate;
    std::function<void()> onSelect;
    ExpanderButton* circle = nullptr;
    ExpanderButton* square = nullptr;

protected:
    void paintEvent(QPaintEvent*) override {
        if (selected_) {
            QPainter p(this);
            p.fillRect(rect(), palette().color(QPalette::Highlight));
        }
    }
    void mousePressEvent(QMouseEvent* e) override {
        if (e->button() == Qt::LeftButton) {
            if (onSelect) onSelect();
            if (onActivate) onActivate();
        }
        e->accept();
    }
    void changeEvent(QEvent* e) override {
        QWidget::changeEvent(e);
        if (e->type() == QEvent::PaletteChange || e->type() == QEvent::EnabledChange) update_colors();
    }

private:
    void update_colors() {
        QColor c = palette().color(QPalette::Text);
        if (ink_ == RowInk::LockedAttribute) c = theme_color("disabled");
        else if (selected_) c = palette().color(QPalette::HighlightedText);
        else if (ink_ == RowInk::ComponentR) c = QColor(230, 0, 0);
        else if (ink_ == RowInk::ComponentG) c = QColor(0, 230, 0);
        else if (ink_ == RowInk::ComponentB) c = QColor(74, 146, 255);
        else if (ink_ == RowInk::SetAttribute) c = QColor(153, 153, 255);
        else if (ink_ == RowInk::Attribute) c = palette().color(QPalette::Text);
        else if (member_) c = palette().color(QPalette::Highlight);
        if (!isEnabled()) c = theme_color("disabled");
        QPalette lp = label_->palette();
        lp.setColor(QPalette::WindowText, c);
        label_->setPalette(lp);
        label_->setStyleSheet(QString("color: %1;").arg(c.name()));
        QFont f = label_->font();
        f.setBold(member_);
        label_->setFont(f);
    }
    bool member_;
    RowInk ink_;
    bool selected_ = false;
    QLabel* label_ = nullptr;
};

class CharacterRelationshipPage : public QWidget {
public:
    explicit CharacterRelationshipPage(QWidget* parent = nullptr) : QWidget(parent) {
        setObjectName("relationshipCharacterPage");
        auto* root = new QVBoxLayout(this);
        root->setContentsMargins(0, 0, 0, 0);
        root->setSpacing(4);
        auto add_panel_menus = [this](QMenuBar* bar, QMenu*& list, QMenu*& edit, QMenu*& show, const QString& suffix) {
            bar->setNativeMenuBar(false);
            auto add = [this, bar](const QString& label, QMenu*& menu, const QString& name) {
                menu = bar->addMenu(label);
                menu->setObjectName(name);
                menu->setToolTipsVisible(true);
                connect(menu, &QMenu::aboutToShow, this, [this, menu] {
                    if (menu->title() == "List") fill_list_menu(menu);
                    else if (menu->title() == "Edit") fill_edit_menu(menu);
                    else fill_show_menu(menu);
                });
            };
            add("List", list, "relListMenu" + suffix);
            add("Edit", edit, "relEditMenu" + suffix);
            add("Show", show, "relShowMenu" + suffix);
        };
        auto* panes = new QHBoxLayout();
        root->addLayout(panes, 1);

        auto* leftCol = new QVBoxLayout();
        auto* char_title = new QLabel("Character Sets", this);
        char_title->setObjectName("relationshipPanelTitle");
        char_title->setAlignment(Qt::AlignCenter);
        leftCol->addWidget(char_title);
        auto* left_menus = new QMenuBar(this);
        left_menus->setObjectName("relationshipCharacterMenuBar");
        add_panel_menus(left_menus, list_menu_, edit_menu_, show_menu_, QString());
        leftCol->addWidget(left_menus);
        char_search_ = new QLineEdit(this);
        char_search_->setObjectName("relationshipCharacterSearch");
        char_search_->setPlaceholderText("Search...");
        char_search_->setClearButtonEnabled(true);
        connect(char_search_, &QLineEdit::textChanged, this, [this] { refresh_all(); });
        leftCol->addWidget(char_search_);
        chars_ = new QTreeWidget(this);
        chars_->setObjectName("relationshipCharacterSets");
        chars_->setHeaderHidden(true);
        chars_->setRootIsDecorated(false);
        chars_->setSelectionMode(QAbstractItemView::ExtendedSelection);
        chars_->setUniformRowHeights(true);
        connect(chars_, &QTreeWidget::itemSelectionChanged, this, [this] { on_character_selected(); });
        leftCol->addWidget(chars_, 1);

        auto* rightCol = new QVBoxLayout();
        auto* objects_title = new QLabel("Objects", this);
        objects_title->setObjectName("relationshipPanelTitle");
        objects_title->setAlignment(Qt::AlignCenter);
        rightCol->addWidget(objects_title);
        auto* right_menus = new QMenuBar(this);
        right_menus->setObjectName("relationshipObjectMenuBar");
        add_panel_menus(right_menus, list_menu_r_, edit_menu_r_, show_menu_r_, "Right");
        rightCol->addWidget(right_menus);
        obj_search_ = new QLineEdit(this);
        obj_search_->setObjectName("relationshipObjectSearch");
        obj_search_->setPlaceholderText("Search...");
        obj_search_->setClearButtonEnabled(true);
        connect(obj_search_, &QLineEdit::textChanged, this, [this] { apply_tree_search(); });
        rightCol->addWidget(obj_search_);
        objects_ = new QTreeWidget(this);
        objects_->setObjectName("relationshipObjects");
        objects_->setHeaderHidden(true);
        objects_->setRootIsDecorated(false);
        objects_->setIndentation(14);
        objects_->setUniformRowHeights(true);
        objects_->setSelectionMode(QAbstractItemView::ExtendedSelection);
        connect(objects_, &QTreeWidget::itemSelectionChanged, this, [this] { update_selection_visuals(); });
        rightCol->addWidget(objects_, 1);

        panes->addLayout(leftCol, 1);
        panes->addLayout(rightCol, 1);

        connect(Host::get(), &Host::sceneChanged, this, [this] {
            if (!busy_) refresh_all();
        });
        refresh_all();
    }

    void set_mode(const QString& mode) {
        mode_ = mode == "members" ? "members" : "attributes";
    }

    void add_selection_to_active() {
        if (active_character_.isEmpty()) return;
        const QStringList objs = scene_selection_objects();
        if (objs.isEmpty()) return;
        exec("character", QJsonObject{{"args", QJsonArray::fromStringList(objs)}, {"addElement", active_character_}});
        reload_active_members();
        rebuild_objects_tree();
    }

    void remove_selection_from_active() {
        if (active_character_.isEmpty()) return;
        const QStringList objs = scene_selection_objects();
        if (objs.isEmpty()) return;
        exec("character", QJsonObject{{"args", QJsonArray::fromStringList(objs)}, {"remove", active_character_}});
        reload_active_members();
        rebuild_objects_tree();
    }

    void refresh_all() {
        current_chars_.clear();
        for (const QString& c : strings(ask("currentCharacters", QJsonObject{{"query", true}}))) current_chars_.insert(long_node(c));
        rebuild_character_list();
        reload_active_members();
        rebuild_objects_tree();
        fill_menus();
    }

private:
    struct ObjSpec {
        QString path;
        QString type;
        QString kind; // transform, shape, deformer, set, other
        bool hasCircle = true;
        bool hasSquare = false;
    };

    QStringList character_paths() {
        QStringList out;
        for (const QString& c : ls(QJsonObject{{"long", true}, {"type", "character"}})) out << long_node(c);
        return out;
    }

    QStringList scene_selection_objects() {
        QStringList out;
        for (const QString& n : ls(QJsonObject{{"long", true}, {"selection", true}, {"objectsOnly", true}})) out << long_node(n);
        return out;
    }

    QStringList scene_selected_characters() {
        QStringList out;
        for (const QString& n : scene_selection_objects())
            if (node_type_of(n) == "character") out << n;
        return out;
    }

    QStringList left_highlighted_characters() {
        QStringList out;
        for (QTreeWidgetItem* it : chars_->selectedItems()) {
            const QString p = it->data(0, Qt::UserRole).toString();
            if (!p.isEmpty() && !out.contains(p)) out << p;
        }
        return out;
    }

    void reload_active_members() {
        active_members_.clear();
        active_member_nodes_.clear();
        if (active_character_.isEmpty()) return;
        for (const QString& raw : strings(ask("character", QJsonObject{{"args", QJsonArray{active_character_}}, {"query", true}}))) {
            if (!raw.contains('.')) continue;
            const QString ch = canonical_channel(raw);
            active_members_.insert(ch);
            active_member_nodes_.insert(ch.left(ch.lastIndexOf('.')));
        }
    }

    void rebuild_character_list() {
        QStringList all = character_paths();
        QString keep = active_character_;
        QSignalBlocker block(chars_);
        chars_->clear();
        const QString pattern = char_search_->text().trimmed();
        QTreeWidgetItem* restore = nullptr;
        QTreeWidgetItem* first = nullptr;
        for (const QString& c : all) {
            if (!auto_load_all_ && !loaded_chars_.contains(c)) continue;
            if (!matches_search(leaf(c), pattern)) continue;
            auto* it = new QTreeWidgetItem(chars_);
            it->setText(0, leaf(c));
            it->setIcon(0, outliner_row_icon("character", chars_->devicePixelRatioF()));
            it->setData(0, Qt::UserRole, c);
            it->setToolTip(0, c);
            if (highlight_current_ && current_chars_.contains(c)) {
                QFont f = it->font(0);
                f.setBold(true);
                it->setFont(0, f);
                it->setForeground(0, palette().color(QPalette::Highlight));
            }
            if (c == keep) restore = it;
            if (!first) first = it;
        }
        if (!restore && pattern.isEmpty()) restore = first;
        if (restore) {
            chars_->setCurrentItem(restore);
            active_character_ = restore->data(0, Qt::UserRole).toString();
        } else if (pattern.isEmpty()) {
            active_character_.clear();
        }
        block.unblock();
    }

    void on_character_selected() {
        if (busy_) return;
        QTreeWidgetItem* cur = chars_->currentItem();
        const QString path = cur ? cur->data(0, Qt::UserRole).toString() : QString();
        if (path == active_character_) return;
        active_character_ = path;
        busy_ = true;
        if (!path.isEmpty()) exec_quiet("currentCharacters", QJsonObject{{"args", QJsonArray{path}}});
        current_chars_.clear();
        if (!path.isEmpty()) current_chars_.insert(long_node(path));
        busy_ = false;
        reload_active_members();
        rebuild_character_list();
        rebuild_objects_tree();
    }

    QString category_of(const QString& type, bool dag) {
        if (type == "objectSet") return "set";
        if (dag) return type == "transform" || type == "joint" || type == "ikHandle" ? "transform" : "shape";
        if (is_deformer_type(type)) return "deformer";
        return "other";
    }

    QList<ObjSpec> top_level_specs() {
        QList<ObjSpec> out;
        QSet<QString> seen;
        const QStringList rawTransforms = ls(QJsonObject{{"long", true}, {"type", "transform"}});
        QStringList transforms;
        QSet<QString> xfSet;
        for (const QString& t : rawTransforms) {
            const QString p = long_node(t);
            if (!transforms.contains(p)) {
                transforms << p;
                xfSet.insert(p);
            }
        }
        QSet<QString> cameras;
        for (const QString& c : parents_of(ls(QJsonObject{{"cameras", true}}))) cameras.insert(long_node(c));
        for (const QString& t : transforms) {
            if (cameras.contains(t)) continue;
            const QStringList par = strings(ask("listRelatives", QJsonObject{{"args", QJsonArray{t}}, {"parent", true}, {"fullPath", true}}));
            const QString parent = par.isEmpty() ? QString() : long_node(par.first());
            if (!parent.isEmpty() && xfSet.contains(parent)) continue;
            const QString ty = node_type_of(t);
            if (ty == "transform" || ty == "joint" || ty == "ikHandle" || ty.isEmpty()) {
                ObjSpec s;
                s.path = t;
                s.type = ty.isEmpty() ? "transform" : ty;
                s.kind = "transform";
                s.hasCircle = true;
                s.hasSquare = true;
                out << s;
                seen.insert(t);
            }
        }
        // Deformer and history nodes: non-DAG nodes the shapes' history holds.
        QSet<QString> dagSet = xfSet;
        QStringList shapes;
        for (const QString& s : ls(QJsonObject{{"long", true}, {"shapes", true}})) {
            const QString sp = long_node(s);
            if (!shapes.contains(sp)) shapes << sp;
            dagSet.insert(sp);
        }
        for (const QString& shape : shapes) {
            for (const QString& raw : strings(ask("listHistory", QJsonObject{{"args", QJsonArray{shape}}}))) {
                const QString p = long_node(raw);
                if (p.isEmpty() || seen.contains(p) || dagSet.contains(p)) continue;
                const QString ty = node_type_of(p);
                if (ty.isEmpty() || ty == "character" || ty == "objectSet" || ty == "clipLibrary" || ty == "clipScheduler" || ty == "clipChannel" ||
                    ty == "animClip" || ty.startsWith("animCurve"))
                    continue;
                ObjSpec s;
                s.path = p;
                s.type = ty;
                s.kind = is_deformer_type(ty) ? "deformer" : "other";
                s.hasCircle = true;
                s.hasSquare = false;
                out << s;
                seen.insert(p);
            }
        }
        // All sets, deformer sets included.
        QSet<QString> engines;
        for (const QString& e : ls(QJsonObject{{"type", "shadingEngine"}})) engines.insert(long_node(e));
        for (const QString& raw : ls(QJsonObject{{"long", true}, {"type", "objectSet"}})) {
            const QString p = long_node(raw);
            if (engines.contains(p) || seen.contains(p)) continue;
            ObjSpec s;
            s.path = p;
            s.type = "objectSet";
            s.kind = "set";
            s.hasCircle = true;
            s.hasSquare = true;
            out << s;
            seen.insert(p);
        }
        for (const QString& raw : ls(QJsonObject{{"long", true}, {"type", "character"}})) {
            const QString p = long_node(raw);
            if (seen.contains(p)) continue;
            ObjSpec s;
            s.path = p;
            s.type = "character";
            s.kind = "set";
            s.hasCircle = true;
            s.hasSquare = true;
            out << s;
            seen.insert(p);
        }
        return out;
    }

    bool object_allowed(const ObjSpec& s) const {
        if (show_obj_kinds_.isEmpty()) return !invert_shown_;
        bool match = false;
        if (show_obj_kinds_.contains("all")) match = true;
        if (show_obj_kinds_.contains("dag") && (s.kind == "transform" || s.kind == "shape")) match = true;
        if (show_obj_kinds_.contains("transform") && s.kind == "transform") match = true;
        if (show_obj_kinds_.contains("shape") && s.kind == "shape") match = true;
        if (show_obj_kinds_.contains("deformer") && s.kind == "deformer") match = true;
        if (show_obj_kinds_.contains("set") && s.kind == "set") match = true;
        if (show_obj_kinds_.contains("other") && s.kind == "other") match = true;
        return invert_shown_ ? !match : match;
    }

    QStringList leaf_attributes(const QString& path) {
        QStringList out;
        const QJsonObject call{{"args", QJsonArray{path}}, {"visible", true}, {"leaf", true}};
        for (const QString& a : strings(ask("listAttr", call)))
            if (a != "message" && !out.contains(a)) out << a;
        return out;
    }

    struct AttrFilterData {
        QSet<QString> keyable;
        QSet<QString> user;
        QSet<QString> connected;
        QSet<QString> driven;
    };

    bool attribute_allowed(const QString& attr, const QString& plug, const AttrFilterData& f) const {
        if (!show_selected_attrs_.isEmpty() && !show_selected_attrs_.contains(plug) && !show_selected_attrs_.contains(attr)) return false;
        bool match = true;
        if (!show_attr_kinds_.isEmpty()) {
            match = false;
            if (show_attr_kinds_.contains("all")) match = true;
            if (show_attr_kinds_.contains("keyable") && f.keyable.contains(attr)) match = true;
            if (show_attr_kinds_.contains("nonkeyable") && !f.keyable.contains(attr)) match = true;
            if (show_attr_kinds_.contains("user") && f.user.contains(attr)) match = true;
            if (show_attr_kinds_.contains("connected") && f.connected.contains(attr)) match = true;
            if (show_attr_kinds_.contains("driven") && f.driven.contains(attr)) match = true;
            if (invert_shown_) match = !match;
        } else if (invert_shown_) {
            match = false;
        }
        return match;
    }

    AttrFilterData attr_filter_data(const QString& path) {
        AttrFilterData f;
        if (show_attr_kinds_.isEmpty() && show_selected_attrs_.isEmpty()) return f;
        for (const QString& a : strings(ask("listAttr", QJsonObject{{"args", QJsonArray{path}}, {"visible", true}, {"leaf", true}, {"keyable", true}}))) f.keyable.insert(a);
        for (const QString& a : strings(ask("listAttr", QJsonObject{{"args", QJsonArray{path}}, {"visible", true}, {"leaf", true}, {"userDefined", true}}))) f.user.insert(a);
        if (show_attr_kinds_.contains("connected") || show_attr_kinds_.contains("driven")) {
            const QJsonArray pairs = ask("listConnections", QJsonObject{{"args", QJsonArray{path}}, {"plugs", true}, {"connections", true}}).toArray();
            for (int i = 0; i + 1 < pairs.size(); i += 2) {
                const QString a = pairs.at(i).toString();
                const QString b = pairs.at(i + 1).toString();
                const QString attr = a.contains('.') ? a.section('.', 1) : QString();
                const QString other = b.contains('.') ? b.section('.', 0, 0) : b;
                if (attr.isEmpty()) continue;
                f.connected.insert(attr);
                const QString ty = node_type_of(other);
                if (ty.startsWith("animCurve")) f.driven.insert(attr);
            }
        }
        return f;
    }

    void add_attribute_item(QTreeWidgetItem* parent, const QString& owner, const QString& attr, bool set_owner) {
        const QString plug = owner + "." + attr;
        auto* it = new QTreeWidgetItem(parent);
        it->setText(0, attr);
        // The row widget draws the label; keep the item's own text for search/tests but don't paint it underneath.
        it->setForeground(0, QBrush(Qt::transparent));
        it->setData(0, Qt::UserRole, owner);
        it->setData(0, Qt::UserRole + 1, "attribute");
        it->setData(0, Qt::UserRole + 2, "attribute");
        it->setData(0, Qt::UserRole + 6, plug);
        const bool member = active_members_.contains(plug);
        it->setData(0, Qt::UserRole + 3, member);
        const bool locked = ask("getAttr", QJsonObject{{"args", QJsonArray{plug}}, {"lock", true}}).toBool();
        auto* row = new CharacterRowWidget(false, false, false, false, attr, member, QString(), QString(), QString(),
                                           attribute_ink(attr, set_owner, locked), objects_);
        row->onSelect = [this, it]() { objects_->setCurrentItem(it); if (!it->isSelected()) it->setSelected(true); };
        row->onActivate = [this, plug]() {
            QTimer::singleShot(0, this, [this, plug] { activate_attribute(plug); });
        };
        objects_->setItemWidget(it, 0, row);
        it->setSizeHint(0, QSize(0, 20));
    }

    void add_member_item(QTreeWidgetItem* parent, const QString& text) {
        auto* it = new QTreeWidgetItem(parent);
        const QString name = text.section('.', 0, -1);
        it->setText(0, text);
        it->setForeground(0, QBrush(Qt::transparent));
        it->setData(0, Qt::UserRole, text);
        it->setData(0, Qt::UserRole + 1, "member");
        it->setData(0, Qt::UserRole + 2, "member");
        it->setData(0, Qt::UserRole + 3, false);
        auto* row = new CharacterRowWidget(false, false, false, false, text, false, QString(), QString(), QString(), RowInk::Normal, objects_);
        row->setEnabled(true);
        objects_->setItemWidget(it, 0, row);
        it->setSizeHint(0, QSize(0, 20));
        Q_UNUSED(name);
    }

    void add_attribute_items(QTreeWidgetItem* parent, const QString& path) {
        const AttrFilterData f = attr_filter_data(path);
        const bool set_owner = is_set_node(path);
        for (const QString& attr : leaf_attributes(path)) {
            const QString plug = path + "." + attr;
            if (!attribute_allowed(attr, plug, f)) continue;
            // The object's own attributes are shown on the object row; member rows have no children.
            add_attribute_item(parent, path, attr, set_owner);
        }
    }

    QStringList expanded_set_members(const QString& set) {
        QStringList out;
        QStringList raw = node_type_of(set) == "character"
            ? strings(ask("character", QJsonObject{{"args", QJsonArray{set}}, {"query", true}}))
            : strings(ask("sets", QJsonObject{{"args", QJsonArray{set}}, {"query", true}}));
        static const QRegularExpression rangeRe("^(.*)\\.(vtx|e|f|map|cv)\\[(\\d+)(?::(\\d+))?\\]$");
        for (const QString& m : raw) {
            const QRegularExpressionMatch mt = rangeRe.match(m);
            if (!mt.hasMatch()) {
                out << m;
                continue;
            }
            const QString base = mt.captured(1) + "." + mt.captured(2) + "[";
            const int first = mt.captured(3).toInt();
            const int last = mt.captured(4).isEmpty() ? first : mt.captured(4).toInt();
            for (int i = first; i <= last && out.size() < 20000; ++i) out << base + QString::number(i) + "]";
        }
        return out;
    }

    void add_set_member_items(QTreeWidgetItem* parent, const QString& set) {
        for (const QString& m : expanded_set_members(set)) add_member_item(parent, m);
    }

    void add_dag_children(QTreeWidgetItem* parent, const QString& path) {
        for (const QString& raw : strings(ask("listRelatives", QJsonObject{{"args", QJsonArray{path}}, {"children", true}, {"fullPath", true}}))) {
            const QString p = long_node(raw);
            if (p.isEmpty()) continue;
            const QString ty = node_type_of(p);
            if (ty.isEmpty()) continue;
            ObjSpec s;
            s.path = p;
            s.type = ty;
            s.kind = category_of(ty, true);
            s.hasCircle = true;
            s.hasSquare = s.kind == "transform" || s.kind == "shape" ? s.kind == "transform" : false;
            add_spec_item(parent, s);
        }
    }

    void add_spec_item(QTreeWidgetItem* parent, const ObjSpec& spec) {
        if (!object_allowed(spec)) return;
        auto* it = parent ? new QTreeWidgetItem(parent) : new QTreeWidgetItem(objects_);
        it->setText(0, leaf(spec.path));
        it->setForeground(0, QBrush(Qt::transparent));
        it->setToolTip(0, spec.path);
        it->setData(0, Qt::UserRole, spec.path);
        it->setData(0, Qt::UserRole + 1, spec.type);
        it->setData(0, Qt::UserRole + 2, spec.kind);
        const bool member = active_member_nodes_.contains(spec.path);
        it->setData(0, Qt::UserRole + 3, member);
        const bool circleOpen = attr_expanded_.contains(spec.path);
        const bool squareOpen = square_expanded_.contains(spec.path);
        const QString circleTip = circleOpen ? "Hide attributes" : "Show attributes";
        const QString squareTip = spec.kind == "set" ? (squareOpen ? "Hide members" : "Show members") : (squareOpen ? "Hide hierarchy" : "Show DAG hierarchy");
        const QString icon_path = spec.path.startsWith('|') ? spec.path.mid(1) : spec.path;
        auto* row = new CharacterRowWidget(spec.hasCircle, circleOpen, spec.hasSquare, squareOpen, leaf(spec.path), member,
                                           circleTip, squareTip, icon_for_path_.value(icon_path), RowInk::Normal, objects_);
        if (spec.hasCircle)
            connect(row->circle, &QToolButton::clicked, this, [this, path = spec.path]() {
                QTimer::singleShot(0, this, [this, path] { toggle_attribute_expansion(path); });
            });
        if (spec.hasSquare)
            connect(row->square, &QToolButton::clicked, this, [this, path = spec.path]() {
                QTimer::singleShot(0, this, [this, path] { toggle_square_expansion(path); });
            });
        row->onSelect = [this, it]() { objects_->setCurrentItem(it); if (!it->isSelected()) it->setSelected(true); };
        row->onActivate = [this, path = spec.path, kind = spec.kind]() {
            QTimer::singleShot(0, this, [this, path, kind] { activate_object(path, kind); });
        };
        objects_->setItemWidget(it, 0, row);
        it->setSizeHint(0, QSize(0, 20));
        if (spec.hasCircle && circleOpen) add_attribute_items(it, spec.path);
        if (spec.hasSquare && squareOpen) {
            if (spec.kind == "set") add_set_member_items(it, spec.path);
            else add_dag_children(it, spec.path);
        }
        if (it->childCount() > 0) it->setExpanded(true);
    }

    void load_outliner_icons() {
        icon_for_path_.clear();
        std::function<void(const QJsonArray&)> walk = [&](const QJsonArray& nodes) {
            for (const QJsonValue& v : nodes) {
                const QJsonObject o = v.toObject();
                const QString path = o["path"].toString();
                const QString ic = o["icon"].toString();
                if (!path.isEmpty() && !ic.isEmpty()) icon_for_path_.insert(path.startsWith('|') ? path.mid(1) : path, ic);
                walk(o["children"].toArray());
            }
        };
        walk(query("outliner", "shapes dg showHidden").toArray());
    }

    void rebuild_objects_tree() {
        objects_->clear();
        load_outliner_icons();
        const QSignalBlocker block(objects_);
        for (const ObjSpec& spec : top_level_specs()) add_spec_item(nullptr, spec);
        apply_tree_search();
        update_selection_visuals();
    }

    void apply_tree_search() {
        const QString pattern = obj_search_->text().trimmed();
        std::function<bool(QTreeWidgetItem*)> walk = [&](QTreeWidgetItem* it) {
            bool childVisible = false;
            for (int i = 0; i < it->childCount(); ++i) childVisible |= walk(it->child(i));
            const bool match = matches_search(it->text(0), pattern);
            const bool vis = match || childVisible;
            it->setHidden(!vis);
            if (childVisible && !pattern.isEmpty()) it->setExpanded(true);
            return vis;
        };
        for (int i = 0; i < objects_->topLevelItemCount(); ++i) walk(objects_->topLevelItem(i));
    }

    void update_selection_visuals() {
        std::function<void(QTreeWidgetItem*)> walk = [&](QTreeWidgetItem* it) {
            if (auto* row = dynamic_cast<CharacterRowWidget*>(objects_->itemWidget(it, 0))) row->set_selected(it->isSelected());
            for (int i = 0; i < it->childCount(); ++i) walk(it->child(i));
        };
        for (int i = 0; i < objects_->topLevelItemCount(); ++i) walk(objects_->topLevelItem(i));
    }

    void toggle_attribute_expansion(const QString& path) {
        if (attr_expanded_.contains(path)) attr_expanded_.remove(path);
        else attr_expanded_.insert(path);
        rebuild_objects_tree();
    }

    void toggle_square_expansion(const QString& path) {
        if (square_expanded_.contains(path)) square_expanded_.remove(path);
        else square_expanded_.insert(path);
        rebuild_objects_tree();
    }

    void activate_object(const QString& path, const QString& kind) {
        if (mode_ != "members" || active_character_.isEmpty() || kind == "set" || kind == "attribute" || kind == "member") return;
        const bool member = active_member_nodes_.contains(path);
        busy_ = true;
        if (member) exec("character", QJsonObject{{"args", QJsonArray{path}}, {"remove", active_character_}});
        else exec("character", QJsonObject{{"args", QJsonArray{path}}, {"addElement", active_character_}});
        busy_ = false;
        reload_active_members();
        rebuild_objects_tree();
    }

    void activate_attribute(const QString& plug) {
        if (mode_ != "attributes" || active_character_.isEmpty()) return;
        const bool member = active_members_.contains(plug);
        busy_ = true;
        if (member) exec("character", QJsonObject{{"args", QJsonArray{plug}}, {"remove", active_character_}});
        else exec("character", QJsonObject{{"args", QJsonArray{plug}}, {"addElement", active_character_}});
        busy_ = false;
        reload_active_members();
        rebuild_objects_tree();
    }

    void fill_menus() {
        for (QMenu* m : {list_menu_, edit_menu_, show_menu_, list_menu_r_, edit_menu_r_, show_menu_r_}) {
            if (!m) continue;
            if (m->title() == "List") fill_list_menu(m);
            else if (m->title() == "Edit") fill_edit_menu(m);
            else fill_show_menu(m);
        }
    }

    void fill_list_menu(QMenu* m) {
        if (m->isVisible()) return;
        m->clear();
        auto* autoAct = m->addAction("Auto Load All Character Sets");
        autoAct->setCheckable(true);
        autoAct->setChecked(auto_load_all_);
        connect(autoAct, &QAction::triggered, this, [this] {
            auto_load_all_ = true;
            loaded_chars_.clear();
            refresh_all();
        });
        auto* manualAct = m->addAction("Manual Load Character Sets");
        manualAct->setCheckable(true);
        manualAct->setChecked(!auto_load_all_);
        connect(manualAct, &QAction::triggered, this, [this] {
            if (auto_load_all_) {
                if (!active_character_.isEmpty()) loaded_chars_.insert(active_character_);
                auto_load_all_ = false;
            }
            refresh_all();
        });
        m->addSeparator();
        m->addAction("Load Character Sets from Selection", this, [this] {
            QStringList toLoad;
            const QStringList selChars = scene_selected_characters();
            toLoad << selChars;
            if (toLoad.isEmpty()) {
                const QStringList selected = scene_selection_objects();
                for (const QString& c : character_paths()) {
                    for (const QString& raw : strings(ask("character", QJsonObject{{"args", QJsonArray{c}}, {"query", true}}))) {
                        if (!raw.contains('.')) continue;
                        const QString ch = canonical_channel(raw);
                        const QString node = ch.left(ch.lastIndexOf('.'));
                        if (selected.contains(node)) {
                            toLoad << c;
                            break;
                        }
                    }
                }
            }
            if (!toLoad.isEmpty()) {
                auto_load_all_ = false;
                for (const QString& c : toLoad) loaded_chars_.insert(c);
            }
            refresh_all();
        });
        m->addAction("Add Character Set from Selection", this, [this] {
            const QStringList selected = scene_selection_objects();
            QJsonObject call;
            if (!selected.isEmpty()) call["args"] = QJsonArray::fromStringList(selected);
            else call["empty"] = true;
            const QJsonValue made = az::exec("character", call);
            const QString c = made.toString();
            if (!c.isEmpty()) {
                auto_load_all_ = false;
                loaded_chars_.insert(long_node(c));
                active_character_ = long_node(c);
            }
            refresh_all();
        });
        m->addAction("Remove Character Set from Selection", this, [this] {
            QStringList remove;
            for (const QString& c : left_highlighted_characters()) remove << c;
            for (const QString& c : scene_selected_characters()) if (!remove.contains(c)) remove << c;
            if (remove.isEmpty()) return;
            if (auto_load_all_) {
                auto_load_all_ = false;
                loaded_chars_.clear();
                for (const QString& c : character_paths()) loaded_chars_.insert(c);
            }
            for (const QString& c : remove) loaded_chars_.remove(c);
            refresh_all();
        });
    }

    void fill_edit_menu(QMenu* m) {
        if (m->isVisible()) return;
        m->clear();
        m->addAction("Delete Highlighted Character Sets", this, [this] {
            QStringList chars = left_highlighted_characters();
            if (chars.isEmpty()) chars = scene_selected_characters();
            if (chars.isEmpty()) return;
            exec("delete", QJsonObject{{"args", QJsonArray::fromStringList(chars)}});
            for (const QString& c : chars) {
                loaded_chars_.remove(c);
                if (active_character_ == c) active_character_.clear();
            }
            refresh_all();
        });
        m->addAction("Remove Highlighted Attributes", this, [this] {
            if (active_character_.isEmpty()) return;
            QStringList plugs;
            for (QTreeWidgetItem* it : objects_->selectedItems())
                if (it->data(0, Qt::UserRole + 2).toString() == "attribute") plugs << it->data(0, Qt::UserRole + 6).toString();
            if (plugs.isEmpty()) plugs = strings(mel("selectedChannelBoxPlugs();"));
            if (plugs.isEmpty()) return;
            busy_ = true;
            exec("character", QJsonObject{{"args", QJsonArray::fromStringList(plugs)}, {"remove", active_character_}});
            busy_ = false;
            reload_active_members();
            rebuild_objects_tree();
        });
        m->addSeparator();
        m->addAction("Select Character Set", this, [this] {
            QStringList chars = left_highlighted_characters();
            if (chars.isEmpty() && !active_character_.isEmpty()) chars << active_character_;
            if (!chars.isEmpty()) exec("select", QJsonObject{{"args", QJsonArray::fromStringList(chars)}});
        });
        m->addAction("Select Character Set Members", this, [this] {
            QStringList chars = left_highlighted_characters();
            if (chars.isEmpty() && !active_character_.isEmpty()) chars << active_character_;
            QStringList nodes;
            for (const QString& c : chars)
                for (const QString& n : strings(ask("character", QJsonObject{{"args", QJsonArray{c}}, {"query", true}, {"nodesOnly", true}}))) {
                    const QString p = long_node(n);
                    if (!nodes.contains(p)) nodes << p;
                }
            if (nodes.isEmpty()) exec("select", QJsonObject{{"clear", true}});
            else exec("select", QJsonObject{{"args", QJsonArray::fromStringList(nodes)}});
        });
        m->addSeparator();
        auto selected_objects = [this]() {
            QStringList objs;
            for (QTreeWidgetItem* it : objects_->selectedItems()) {
                const QString k = it->data(0, Qt::UserRole + 2).toString();
                if (k == "transform" || k == "shape" || k == "deformer" || k == "other" || k == "set") {
                    const QString p = it->data(0, Qt::UserRole).toString();
                    if (!objs.contains(p)) objs << p;
                }
            }
            if (objs.isEmpty()) objs = scene_selection_objects();
            return objs;
        };
        m->addAction("Add Objects to Character Set", this, [this, selected_objects] {
            if (active_character_.isEmpty()) return;
            const QStringList objs = selected_objects();
            if (objs.isEmpty()) return;
            exec("character", QJsonObject{{"args", QJsonArray::fromStringList(objs)}, {"addElement", active_character_}});
            reload_active_members();
            rebuild_objects_tree();
        });
        m->addAction("Remove Objects from Character Set", this, [this, selected_objects] {
            if (active_character_.isEmpty()) return;
            const QStringList objs = selected_objects();
            if (objs.isEmpty()) return;
            exec("character", QJsonObject{{"args", QJsonArray::fromStringList(objs)}, {"remove", active_character_}});
            reload_active_members();
            rebuild_objects_tree();
        });
        m->addAction("Create Character Set", this, [this] { show_create_character_set_options(this); });
        m->addSeparator();
        auto* hl = m->addAction("Highlight Current Character Sets");
        hl->setCheckable(true);
        hl->setChecked(highlight_current_);
        connect(hl, &QAction::triggered, this, [this] {
            highlight_current_ = !highlight_current_;
            exec_quiet("optionVar", QJsonObject{{"intValue", QJsonArray{"relationshipHighlightCurrent", highlight_current_ ? 1 : 0}}});
            refresh_all();
        });
        m->addAction("Make Highlighted Character Sets Current", this, [this] {
            QStringList chars = left_highlighted_characters();
            if (chars.isEmpty() && !active_character_.isEmpty()) chars << active_character_;
            if (chars.isEmpty()) return;
            exec("currentCharacters", QJsonObject{{"args", QJsonArray::fromStringList(chars)}});
            refresh_all();
        });
    }

    void fill_show_menu(QMenu* m) {
        if (m->isVisible()) return;
        m->clear();
        auto checkFilter = [this](QMenu* menu, const QString& label, const QString& key, QSet<QString>& set) {
            QAction* a = menu->addAction(label);
            a->setCheckable(true);
            a->setChecked(set.contains(key));
            QSet<QString>* target = &set;
            connect(a, &QAction::triggered, this, [this, key, target](bool on) {
                if (key == "all") {
                    if (on) {
                        target->clear();
                        target->insert("all");
                    } else {
                        target->remove("all");
                    }
                } else if (on) {
                    target->remove("all");
                    target->insert(key);
                } else {
                    target->remove(key);
                }
                rebuild_objects_tree();
            });
        };
        QMenu* objMenu = m->addMenu("Objects");
        objMenu->setToolTipsVisible(true);
        objMenu->addAction("Clear Below", this, [this] {
            show_obj_kinds_.clear();
            rebuild_objects_tree();
        });
        objMenu->addSeparator();
        for (const auto& pair : QList<QPair<QString, QString>>{{"All Objects", "all"}, {"DAG Objects", "dag"}, {"Transform Nodes", "transform"},
                                                               {"Shape Nodes", "shape"}, {"Deformer Nodes", "deformer"}, {"Sets", "set"}, {"Other Nodes", "other"}})
            checkFilter(objMenu, pair.first, pair.second, show_obj_kinds_);
        QMenu* attrMenu = m->addMenu("Attributes");
        attrMenu->setToolTipsVisible(true);
        attrMenu->addAction("Clear Below", this, [this] {
            show_attr_kinds_.clear();
            show_selected_attrs_.clear();
            rebuild_objects_tree();
        });
        attrMenu->addSeparator();
        for (const auto& pair : QList<QPair<QString, QString>>{{"All Attributes", "all"}, {"Keyable Attributes", "keyable"},
                                                               {"Non-Keyable Attributes", "nonkeyable"}, {"User Defined Attributes", "user"},
                                                               {"Connected Attributes", "connected"}, {"Driven Attributes", "driven"}})
            checkFilter(attrMenu, pair.first, pair.second, show_attr_kinds_);
        m->addSeparator();
        auto* invert = m->addAction("Invert Shown");
        invert->setCheckable(true);
        invert->setChecked(invert_shown_);
        connect(invert, &QAction::triggered, this, [this](bool on) {
            invert_shown_ = on;
            rebuild_objects_tree();
        });
        m->addAction("Show All", this, [this] {
            show_obj_kinds_.clear();
            show_attr_kinds_.clear();
            show_selected_attrs_.clear();
            invert_shown_ = false;
            rebuild_objects_tree();
        });
        m->addSeparator();
        m->addAction("Show Selected Type(s)", this, [this] {
            QSet<QString> kinds;
            QStringList items;
            for (QTreeWidgetItem* it : objects_->selectedItems()) items << it->data(0, Qt::UserRole + 2).toString();
            for (const QString& k : items) {
                if (k == "transform" || k == "shape" || k == "deformer" || k == "set" || k == "other") kinds.insert(k);
            }
            if (!kinds.isEmpty()) {
                show_obj_kinds_ = kinds;
                rebuild_objects_tree();
            }
        });
        m->addAction("Show Selected Attribute(s)", this, [this] {
            QSet<QString> plugs;
            for (QTreeWidgetItem* it : objects_->selectedItems()) {
                if (it->data(0, Qt::UserRole + 2).toString() == "attribute") plugs.insert(it->data(0, Qt::UserRole + 6).toString());
            }
            if (!plugs.isEmpty()) {
                show_selected_attrs_ = plugs;
                rebuild_objects_tree();
            }
        });
        QAction* createEntry = m->addAction("Create Entry...");
        createEntry->setEnabled(false);
        createEntry->setToolTip("Not implemented yet");
        QAction* deleteEntry = m->addAction("Delete Entry...");
        deleteEntry->setEnabled(false);
        deleteEntry->setToolTip("Not implemented yet");
        m->addSeparator();
        QAction* aux = m->addAction("Show Auxiliary Nodes");
        aux->setCheckable(true);
        aux->setEnabled(false);
        aux->setToolTip("Not implemented yet");
        QAction* auxWin = m->addAction("Auxiliary Nodes...");
        auxWin->setEnabled(false);
        auxWin->setToolTip("Not implemented yet");
    }

    QMenu* list_menu_ = nullptr;
    QMenu* edit_menu_ = nullptr;
    QMenu* show_menu_ = nullptr;
    QMenu* list_menu_r_ = nullptr;
    QMenu* edit_menu_r_ = nullptr;
    QMenu* show_menu_r_ = nullptr;
    QLineEdit* char_search_ = nullptr;
    QLineEdit* obj_search_ = nullptr;
    QTreeWidget* chars_ = nullptr;
    QTreeWidget* objects_ = nullptr;
    QString active_character_;
    QString mode_ = "attributes";
    QSet<QString> active_members_;
    QSet<QString> active_member_nodes_;
    QHash<QString, QString> icon_for_path_;
    QSet<QString> loaded_chars_;
    QSet<QString> current_chars_;
    QSet<QString> attr_expanded_;
    QSet<QString> square_expanded_;
    QSet<QString> show_obj_kinds_;
    QSet<QString> show_attr_kinds_;
    QSet<QString> show_selected_attrs_;
    bool auto_load_all_ = true;
    bool highlight_current_ = true;
    bool invert_shown_ = false;
    bool busy_ = false;
};

// The Create Character Set Options window in Character Sets > Edit.
class CreateCharacterSetOptionsDialog : public QDialog {
public:
    explicit CreateCharacterSetOptionsDialog(QWidget* parent) : QDialog(parent, editor_window_flags()) {
        setObjectName("createCharacterSetOptions");
        setWindowTitle("Create Character Set Options");
        auto* root = new QVBoxLayout(this);
        root->setContentsMargins(10, 10, 10, 10);
        root->setSpacing(8);
        auto* menus = new QMenuBar(this);
        menus->setNativeMenuBar(false);
        root->addWidget(menus);

        auto* character = new QGroupBox("Character", this);
        auto* cf = new QFormLayout(character);
        name_ = new QLineEdit(character);
        name_->setObjectName("createCharacterNameField");
        cf->addRow("Name:", name_);
        hierarchy_ = new QCheckBox("Include Hierarchy below selected node", character);
        hierarchy_->setObjectName("createCharacterHierarchyCheck");
        cf->addRow(QString(), hierarchy_);
        root->addWidget(character);

        auto* attributes = new QGroupBox("Attributes", this);
        auto* av = new QVBoxLayout(attributes);
        auto* includeRow = new QHBoxLayout();
        auto* includeLabel = new QLabel("Include:", attributes);
        includeLabel->setFixedWidth(70);
        includeRow->addWidget(includeLabel);
        auto* attrCol = new QVBoxLayout();
        attr_group_ = new QButtonGroup(this);
        all_keyable_ = new QRadioButton("All keyable", attributes);
        from_channel_box_ = new QRadioButton("From Channel Box", attributes);
        all_except_ = new QRadioButton("All keyable except", attributes);
        all_keyable_->setObjectName("createCharacterAllKeyable");
        from_channel_box_->setObjectName("createCharacterFromChannelBox");
        all_except_->setObjectName("createCharacterAllKeyableExcept");
        for (QRadioButton* r : {all_keyable_, from_channel_box_, all_except_}) {
            attr_group_->addButton(r);
            attrCol->addWidget(r);
        }
        includeRow->addLayout(attrCol, 1);
        av->addLayout(includeRow);
        auto* checks = new QHBoxLayout();
        checks->setContentsMargins(74, 0, 0, 0);
        checks->setSpacing(10);
        ex_t_ = new QCheckBox("Translate", attributes);
        ex_r_ = new QCheckBox("Rotate", attributes);
        ex_s_ = new QCheckBox("Scale", attributes);
        ex_v_ = new QCheckBox("Visibility", attributes);
        ex_dyn_ = new QCheckBox("Dynamic", attributes);
        ex_t_->setObjectName("createCharacterExcludeTranslate");
        ex_r_->setObjectName("createCharacterExcludeRotate");
        ex_s_->setObjectName("createCharacterExcludeScale");
        ex_v_->setObjectName("createCharacterExcludeVisibility");
        ex_dyn_->setObjectName("createCharacterExcludeDynamic");
        for (QCheckBox* c : {ex_t_, ex_r_, ex_s_, ex_v_, ex_dyn_}) checks->addWidget(c);
        checks->addStretch(1);
        av->addLayout(checks);
        root->addWidget(attributes);

        auto* redirect = new QGroupBox("Redirection", this);
        auto* rv = new QVBoxLayout(redirect);
        redirect_ = new QCheckBox("Redirect character", redirect);
        redirect_->setObjectName("createCharacterRedirectBox");
        rv->addWidget(redirect_);
        auto* redCol = new QVBoxLayout();
        redCol->setContentsMargins(20, 0, 0, 0);
        redirect_group_ = new QButtonGroup(this);
        red_both_ = new QRadioButton("Rotation and translation", redirect);
        red_rot_ = new QRadioButton("Rotation only", redirect);
        red_trans_ = new QRadioButton("Translation only", redirect);
        red_both_->setObjectName("createCharacterRotationTranslationRB");
        red_rot_->setObjectName("createCharacterRotationRB");
        red_trans_->setObjectName("createCharacterTranslationRB");
        for (QRadioButton* r : {red_both_, red_rot_, red_trans_}) {
            redirect_group_->addButton(r);
            redCol->addWidget(r);
        }
        rv->addLayout(redCol);
        root->addWidget(redirect);

        auto* buttons = new QHBoxLayout();
        buttons->addStretch(1);
        auto* create = new QPushButton("Create Character Set", this);
        create->setObjectName("createCharacterSetButton");
        create->setDefault(true);
        auto* apply = new QPushButton("Apply", this);
        apply->setObjectName("createCharacterApplyButton");
        auto* close = new QPushButton("Close", this);
        close->setObjectName("createCharacterCloseButton");
        buttons->addWidget(create);
        buttons->addWidget(apply);
        buttons->addWidget(close);
        root->addLayout(buttons);
        QMenu* edit_menu = menus->addMenu("Edit");
        edit_menu->addAction("Create Character Set", this, [create] { create->click(); });
        edit_menu->addAction("Apply", this, [apply] { apply->click(); });
        edit_menu->addAction("Close", this, [close] { close->click(); });
        QMenu* help_menu = menus->addMenu("Help");
        QAction* help = help_menu->addAction("Create Character Set Options Help...");
        help->setEnabled(false);
        help->setToolTip("Not implemented yet");

        connect(all_except_, &QRadioButton::toggled, this, [this] { update_enabled(); });
        connect(all_keyable_, &QRadioButton::toggled, this, [this] { update_enabled(); });
        connect(from_channel_box_, &QRadioButton::toggled, this, [this] { update_enabled(); });
        connect(redirect_, &QCheckBox::toggled, this, [this] { update_enabled(); });
        connect(create, &QPushButton::clicked, this, [this] {
            store_options();
            if (create_character()) accept();
        });
        connect(apply, &QPushButton::clicked, this, [this] {
            store_options();
            create_character();
        });
        connect(close, &QPushButton::clicked, this, [this] {
            store_options();
            reject();
        });
        load_options();
        update_enabled();
    }

private:
    int option_int(const QString& key, int fallback) const {
        if (!ask("optionVar", QJsonObject{{"args", QJsonArray{key}}, {"exists", true}}).toBool()) return fallback;
        const QJsonValue v = ask("optionVar", QJsonObject{{"args", QJsonArray{key}}, {"query", true}});
        if (v.isDouble()) return v.toInt();
        if (v.isBool()) return v.toBool() ? 1 : 0;
        return fallback;
    }
    QString option_string(const QString& key, const QString& fallback) const {
        if (!ask("optionVar", QJsonObject{{"args", QJsonArray{key}}, {"exists", true}}).toBool()) return fallback;
        const QJsonValue v = ask("optionVar", QJsonObject{{"args", QJsonArray{key}}, {"query", true}});
        return v.isString() ? v.toString() : fallback;
    }
    void set_option_string(const QString& key, const QString& value) const {
        exec_quiet("optionVar", QJsonObject{{"stringValue", QJsonArray{key, value}}});
    }
    void set_option_int(const QString& key, int value) const {
        exec_quiet("optionVar", QJsonObject{{"intValue", QJsonArray{key, value}}});
    }

    void load_options() {
        name_->setText(option_string("createCharacterName", "character1"));
        hierarchy_->setChecked(option_int("createCharacterHierarchy", 1) == 2);
        const int attrs = option_int("createCharacterAttributes", 1);
        if (attrs == 2) from_channel_box_->setChecked(true);
        else if (attrs == 3) all_except_->setChecked(true);
        else all_keyable_->setChecked(true);
        ex_t_->setChecked(option_int("createCharacterExcludeTranslate", 0) != 0);
        ex_r_->setChecked(option_int("createCharacterExcludeRotate", 0) != 0);
        ex_s_->setChecked(option_int("createCharacterExcludeScale", 0) != 0);
        ex_v_->setChecked(option_int("createCharacterExcludeVisibility", 1) != 0);
        ex_dyn_->setChecked(option_int("createCharacterExcludeDynamic", 0) != 0);
        redirect_->setChecked(option_int("createCharacterRedirect", 0) != 0);
        const int red = option_int("createCharacterRedirection", 0);
        if (red == 1) red_rot_->setChecked(true);
        else if (red == 2) red_trans_->setChecked(true);
        else red_both_->setChecked(true);
    }

    void store_options() const {
        set_option_string("createCharacterName", name_->text().trimmed());
        set_option_int("createCharacterHierarchy", hierarchy_->isChecked() ? 2 : 1);
        set_option_int("createCharacterAttributes", all_except_->isChecked() ? 3 : from_channel_box_->isChecked() ? 2 : 1);
        set_option_int("createCharacterExcludeTranslate", ex_t_->isChecked() ? 1 : 0);
        set_option_int("createCharacterExcludeRotate", ex_r_->isChecked() ? 1 : 0);
        set_option_int("createCharacterExcludeScale", ex_s_->isChecked() ? 1 : 0);
        set_option_int("createCharacterExcludeVisibility", ex_v_->isChecked() ? 1 : 0);
        set_option_int("createCharacterExcludeDynamic", ex_dyn_->isChecked() ? 1 : 0);
        set_option_int("createCharacterRedirect", redirect_->isChecked() ? 1 : 0);
        set_option_int("createCharacterRedirection", red_rot_->isChecked() ? 1 : red_trans_->isChecked() ? 2 : 0);
    }

    void update_enabled() {
        const bool except = all_except_->isChecked();
        for (QCheckBox* c : {ex_t_, ex_r_, ex_s_, ex_v_, ex_dyn_}) c->setEnabled(except);
        const bool red = redirect_->isChecked();
        for (QRadioButton* r : {red_both_, red_rot_, red_trans_}) r->setEnabled(red);
    }

    bool create_character() {
        QString name = name_->text().trimmed();
        if (name.isEmpty()) name = "character1";
        const QStringList selected = ls(QJsonObject{{"long", true}, {"selection", true}, {"objectsOnly", true}});
        const int mode = all_except_->isChecked() ? 3 : from_channel_box_->isChecked() ? 2 : 1;
        QStringList members;
        if (mode == 2) {
            members = strings(mel("selectedChannelBoxPlugs();"));
            if (members.isEmpty()) {
                QMessageBox::warning(this, "Create Character Set", "Select the channels for the character set in the Channel Box.");
                return false;
            }
        } else {
            members = selected;
            if (hierarchy_->isChecked()) {
                for (const QString& o : selected) {
                    for (const QString& d : strings(ask("listRelatives", QJsonObject{{"args", QJsonArray{o}}, {"allDescendents", true}, {"fullPath", true}}))) {
                        const QString p = long_node(d);
                        if (p.isEmpty() || members.contains(p)) continue;
                        if (node_type_of(p) == "transform") members << p;
                    }
                }
            }
            if (members.isEmpty()) {
                QMessageBox::warning(this, "Create Character Set", "Select the objects for the character set.");
                return false;
            }
        }
        QJsonObject call{{"args", QJsonArray::fromStringList(members)}, {"name", name}};
        if (mode == 3) {
            if (ex_t_->isChecked()) call["excludeTranslate"] = true;
            if (ex_r_->isChecked()) call["excludeRotate"] = true;
            if (ex_s_->isChecked()) call["excludeScale"] = true;
            if (ex_v_->isChecked()) call["excludeVisibility"] = true;
            if (ex_dyn_->isChecked()) call["excludeDynamic"] = true;
        }
        const QJsonValue made = az::exec("character", call);
        const QString charPath = made.toString();
        if (made.isUndefined() || charPath.isEmpty()) {
            QMessageBox::warning(this, "Create Character Set", "The character set could not be made.");
            return false;
        }
        if (redirect_->isChecked() && !selected.isEmpty()) {
            const int redMode = red_rot_->isChecked() ? 1 : red_trans_->isChecked() ? 2 : 0;
            QString root = selected.first();
            root.replace("\\", "\\\\").replace("\"", "\\\"");
            const QJsonValue off = mel(QString("doAddAnimationOffsetArgList(\"1\", {\"%1\", \"%2\"});").arg(root).arg(redMode));
            const QString offPath = off.toString();
            if (!offPath.isEmpty())
                az::exec("connectAttr", QJsonObject{{"args", QJsonArray{offPath + ".message", charPath + ".offsetNode"}}, {"force", true}});
        }
        az::exec("currentCharacters", QJsonObject{{"args", QJsonArray{charPath}}});
        if (!selected.isEmpty()) az::exec("select", QJsonObject{{"args", QJsonArray::fromStringList(selected)}});
        return true;
    }

    QLineEdit* name_ = nullptr;
    QCheckBox* hierarchy_ = nullptr;
    QButtonGroup* attr_group_ = nullptr;
    QRadioButton* all_keyable_ = nullptr;
    QRadioButton* from_channel_box_ = nullptr;
    QRadioButton* all_except_ = nullptr;
    QCheckBox* ex_t_ = nullptr;
    QCheckBox* ex_r_ = nullptr;
    QCheckBox* ex_s_ = nullptr;
    QCheckBox* ex_v_ = nullptr;
    QCheckBox* ex_dyn_ = nullptr;
    QCheckBox* redirect_ = nullptr;
    QButtonGroup* redirect_group_ = nullptr;
    QRadioButton* red_both_ = nullptr;
    QRadioButton* red_rot_ = nullptr;
    QRadioButton* red_trans_ = nullptr;
};

class RelationshipEditor : public QDialog {
public:
    explicit RelationshipEditor(QWidget* parent) : QDialog(parent, editor_window_flags()) {
        setObjectName("relationshipEditor");
        setWindowTitle("Relationship Editor");
        resize(820, 520);
        auto* root = new QVBoxLayout(this);
        root->setContentsMargins(6, 6, 6, 6);
        root->setSpacing(4);
        auto* menus = new QMenuBar(this);
        menus->setNativeMenuBar(false);
        QMenu* options = menus->addMenu("Options");
        options->addAction("Create Character Set...", this, [this] { show_create_character_set_options(this); });
        QMenu* help = menus->addMenu("Help");
        help->addAction("Relationship Editor Help...", [] { mel_action("showHelp relationshipEditor;"); });
        root->addWidget(menus);
        auto* toolbar = new QHBoxLayout();
        toolbar->setSpacing(4);
        kind_ = new QComboBox(this);
        for (const Kind& k : kKinds) kind_->addItem(k.label, k.id);
        kind_->setFixedWidth(180);
        toolbar->addWidget(kind_);
        character_mode_ = new QComboBox(this);
        character_mode_->setObjectName("relationshipCharacterMode");
        character_mode_->addItem("Character editing", "attributes");
        character_mode_->addItem("Character membership", "members");
        character_mode_->setToolTip("Show the character's member objects or edit its attribute channels");
        character_mode_->setFixedWidth(180);
        toolbar->addWidget(character_mode_);
        auto asset_icon = [](bool plus) {
            QPixmap pm(16, 16);
            pm.fill(Qt::transparent);
            QPainter p(&pm);
            p.setRenderHint(QPainter::Antialiasing, true);
            p.setPen(QPen(QColor(230, 60, 60), 1.4));
            p.setBrush(QColor(230, 60, 60));
            p.drawRoundedRect(QRectF(2, 2, 12, 12), 2, 2);
            p.setPen(QPen(Qt::white, 1.6));
            p.drawLine(QPointF(5, 8), QPointF(11, 8));
            if (plus) p.drawLine(QPointF(8, 5), QPointF(8, 11));
            return QIcon(pm);
        };
        add_button_ = new QToolButton(this);
        add_button_->setObjectName("relationshipAddObjects");
        add_button_->setAutoRaise(true);
        add_button_->setFixedSize(20, 20);
        add_button_->setIcon(asset_icon(true));
        add_button_->setToolTip("Add Selected Objects to Character Set");
        toolbar->addWidget(add_button_);
        remove_button_ = new QToolButton(this);
        remove_button_->setObjectName("relationshipRemoveObjects");
        remove_button_->setAutoRaise(true);
        remove_button_->setFixedSize(20, 20);
        remove_button_->setIcon(asset_icon(false));
        remove_button_->setToolTip("Remove Selected Objects from Character Set");
        toolbar->addWidget(remove_button_);
        toolbar->addStretch(1);
        root->addLayout(toolbar);
        connect(add_button_, &QToolButton::clicked, this, [this] { characters_->add_selection_to_active(); });
        connect(remove_button_, &QToolButton::clicked, this, [this] { characters_->remove_selection_from_active(); });
        auto* panes = new QHBoxLayout();
        root->addLayout(panes, 1);
        generic_ = new QWidget(this);
        generic_->setObjectName("relationshipGenericPage");
        auto* gpanes = new QHBoxLayout(generic_);
        gpanes->setContentsMargins(0, 0, 0, 0);
        auto* lcol = new QVBoxLayout();
        auto* rcol = new QVBoxLayout();
        left_title_ = new QLabel(generic_);
        right_title_ = new QLabel(generic_);
        left_ = new QListWidget(generic_);
        right_ = new QListWidget(generic_);
        left_->setSelectionMode(QAbstractItemView::SingleSelection);
        right_->setSelectionMode(QAbstractItemView::MultiSelection);
        lcol->addWidget(left_title_);
        lcol->addWidget(left_, 1);
        rcol->addWidget(right_title_);
        rcol->addWidget(right_, 1);
        gpanes->addLayout(lcol, 1);
        gpanes->addLayout(rcol, 1);
        characters_ = new CharacterRelationshipPage(this);
        panes->addWidget(generic_, 1);
        panes->addWidget(characters_, 1);
        connect(kind_, &QComboBox::currentIndexChanged, this, [this] { update_page(); });
        connect(character_mode_, &QComboBox::currentIndexChanged, this, [this] { update_page(); });
        connect(left_, &QListWidget::currentRowChanged, this, [this] {
            if (busy_) return;
            if (kind() == "characters" && left_->currentItem()) {
                const QString c = left_->currentItem()->data(Qt::UserRole).toString();
                az::exec_quiet("currentCharacters", QJsonObject{{"args", QJsonArray{c}}});
                Host::get()->poke();
            }
            show_members();
        });
        connect(right_, &QListWidget::itemClicked, this, [this](QListWidgetItem* it) { toggle(it); });
        connect(Host::get(), &Host::sceneChanged, this, [this] {
            if (!busy_ && kind() != "characters") refresh();
        });
        update_page();
    }

    void set_kind(const QString& id) {
        int i = kind_->findData(id);
        if (i >= 0 && i != kind_->currentIndex()) kind_->setCurrentIndex(i);
        else update_page();
    }

    void reject() override {
        if (isWindow()) QDialog::reject();
    }

private:
    QString kind() const { return kind_->currentData().toString(); }
    bool attribute_mode() const { return kind() == "characters" && character_mode_ && character_mode_->currentData().toString() == "attributes"; }

    void update_page() {
        const bool chars = kind() == "characters";
        if (kind_) kind_->setVisible(!chars);
        if (character_mode_) character_mode_->setVisible(chars);
        if (add_button_) add_button_->setVisible(chars);
        if (remove_button_) remove_button_->setVisible(chars);
        characters_->setVisible(chars);
        generic_->setVisible(!chars);
        if (chars) {
            characters_->set_mode(character_mode_ ? character_mode_->currentData().toString() : "attributes");
            characters_->refresh_all();
        } else {
            refresh();
        }
    }

    QStringList lights() { return parents_of(ls({{"lights", true}})); }

    // Every transform but the cameras' and, for light linking, the lights'.
    QStringList objects() {
        QStringList skip = parents_of(ls({{"cameras", true}}));
        if (kind() == "lightCentric" || kind() == "objectCentric") skip += lights();
        QStringList out;
        for (const QString& t : ls({{"long", true}, {"type", "transform"}}))
            if (!skip.contains(t)) out << t;
        return out;
    }

    QStringList containers() {
        const QString k = kind();
        if (k == "displayLayers") {
            QStringList out = ls({{"type", "displayLayer"}});
            out.removeAll("defaultLayer");
            return out;
        }
        if (k == "shadingGroups") return ls({{"type", "shadingEngine"}});
        if (k == "characters") return ls({{"type", "character"}});
        if (k == "lightCentric") return lights();
        if (k == "objectCentric") return objects();
        QStringList engines = ls({{"type", "shadingEngine"}});
        QStringList out;
        for (const QString& s : ls({{"type", "objectSet"}})) {
            if (engines.contains(s)) continue;
            if (is_deformer_set(s) == (k == "deformerSets")) out << s;
        }
        return out;
    }

    QStringList raw_members(const QString& c) {
        const QString k = kind();
        if (k == "displayLayers") return strings(ask("editDisplayLayerMembers", QJsonObject{{"args", QJsonArray{c}}, {"query", true}, {"fullNames", true}}));
        if (k == "characters") return strings(ask("character", QJsonObject{{"args", QJsonArray{c}}, {"query", true}, {"nodesOnly", true}}));
        if (k == "lightCentric") return strings(ask("lightlink", QJsonObject{{"query", true}, {"light", c}}));
        if (k == "objectCentric") return strings(ask("lightlink", QJsonObject{{"query", true}, {"object", c}}));
        return strings(ask("sets", QJsonObject{{"args", QJsonArray{c}}, {"query", true}}));
    }

    // The members as long transform names: a shape or a component stands for its transform.
    QSet<QString> members(const QString& c) {
        QSet<QString> out;
        for (QString m : raw_members(c)) {
            m = m.section('.', 0, 0);
            for (const QString& l : ls({{"long", true}}, {m})) {
                if (right_names_.contains(l)) out.insert(l);
                else
                    for (const QString& p : parents_of({l})) out.insert(p);
            }
        }
        return out;
    }

    // The attribute plugs available for Character Editing: the selected objects' keyable channels plus the selected
    // character's existing members, so channels can be added to and removed from the set.
    QStringList attribute_plugs(const QString& character) {
        QStringList out;
        auto add = [&](const QString& plug) {
            if (!plug.contains('.') || out.contains(plug)) return;
            out << plug;
        };
        if (!character.isEmpty())
            for (const QString& p : strings(ask("character", QJsonObject{{"args", QJsonArray{character}}, {"query", true}})))
                add(p);
        QStringList selected;
        for (const QJsonValue& v : state()["selection"].toArray()) {
            const QString n = v.toString().section('.', 0, 0);
            if (!n.isEmpty() && !selected.contains(n)) selected << n;
        }
        for (const QString& n : selected)
            for (const QJsonValue& av : ask("listAttr", QJsonObject{{"args", QJsonArray{n}}, {"keyable", true}}).toArray()) {
                const QString a = av.toString();
                if (!a.isEmpty() && !a.contains('[')) add(n + "." + a);
            }
        return out;
    }

    bool plug_in_character(const QString& character, const QString& plug) const {
        return ask("character", QJsonObject{{"args", QJsonArray{plug}}, {"isMember", character}}).toBool();
    }

    void refresh() {
        const Kind* k = &kKinds[qMax(0, kind_->currentIndex())];
        const bool chars = kind() == "characters";
        left_title_->setText(k->left);
        right_title_->setText(chars && attribute_mode() ? "Attributes" : k->right);
        QStringList current_chars;
        if (chars)
            for (const QJsonValue& v : ask("currentCharacters", QJsonObject{{"query", true}}).toArray()) current_chars << v.toString();
        QString was = left_->currentItem() ? left_->currentItem()->data(Qt::UserRole).toString() : QString();
        QSignalBlocker b(left_);
        left_->clear();
        for (const QString& c : containers()) {
            auto* it = new QListWidgetItem(leaf(c), left_);
            it->setData(Qt::UserRole, c);
            if (chars) {
                const bool is_current = current_chars.contains(c);
                it->setData(Qt::UserRole + 1, is_current);
                if (is_current) {
                    QFont f = it->font();
                    f.setBold(true);
                    it->setFont(f);
                    it->setToolTip("Current character set");
                }
            }
            if (c == was) left_->setCurrentItem(it);
        }
        if (!left_->currentItem() && left_->count()) left_->setCurrentRow(0);
        right_->clear();
        if (chars && attribute_mode()) {
            const QString character = left_->currentItem() ? left_->currentItem()->data(Qt::UserRole).toString() : QString();
            right_names_ = attribute_plugs(character);
        } else {
            right_names_ = kind() == "objectCentric" ? lights() : objects();
        }
        for (const QString& o : right_names_) {
            auto* it = new QListWidgetItem(chars && attribute_mode() ? o : QString(2 * qMax(0, o.count('|') - 1), ' ') + leaf(o), right_);
            it->setData(Qt::UserRole, o);
        }
        show_members();
    }

    void show_members() {
        const QSignalBlocker b(right_);
        right_->clearSelection();
        if (!left_->currentItem()) return;
        const QString c = left_->currentItem()->data(Qt::UserRole).toString();
        if (attribute_mode()) {
            for (int i = 0; i < right_->count(); ++i) {
                const QString plug = right_->item(i)->data(Qt::UserRole).toString();
                right_->item(i)->setSelected(plug_in_character(c, plug));
            }
            return;
        }
        QSet<QString> in = members(c);
        for (int i = 0; i < right_->count(); ++i)
            right_->item(i)->setSelected(in.contains(right_->item(i)->data(Qt::UserRole).toString()));
    }

    void toggle(QListWidgetItem* it) {
        if (!left_->currentItem()) return;
        const QString c = left_->currentItem()->data(Qt::UserRole).toString();
        const QString o = it->data(Qt::UserRole).toString();
        const bool add = it->isSelected();
        const QString k = kind();
        busy_ = true;
        if (k == "characters" && attribute_mode()) {
            const bool member = plug_in_character(c, o);
            az::exec("character", QJsonObject{{"args", QJsonArray{o}}, {member ? "remove" : "addElement", c}});
        } else if (k == "displayLayers") {
            az::exec("editDisplayLayerMembers", QJsonObject{{"args", QJsonArray{add ? c : QString("defaultLayer"), o}}});
        } else if (k == "characters") {
            az::exec("character", QJsonObject{{"args", QJsonArray{o}}, {add ? "addElement" : "remove", c}});
        } else if (k == "lightCentric" || k == "objectCentric") {
            QString light = k == "lightCentric" ? c : o, object = k == "lightCentric" ? o : c;
            az::exec("lightlink", QJsonObject{{add ? "make" : "b", true}, {"light", light}, {"object", object}});
        } else if (k == "shadingGroups") {
            if (add) az::exec("sets", QJsonObject{{"args", QJsonArray{o}}, {"edit", true}, {"forceElement", c}});
            else az::exec("sets", QJsonObject{{"args", QJsonArray{o}}, {"remove", c}});
        } else {
            az::exec("sets", QJsonObject{{"args", QJsonArray{o}}, {add ? "addElement" : "remove", c}});
        }
        busy_ = false;
        show_members();
    }

    QComboBox* kind_;
    QComboBox* character_mode_ = nullptr;
    QToolButton* add_button_ = nullptr;
    QToolButton* remove_button_ = nullptr;
    QWidget* generic_ = nullptr;
    CharacterRelationshipPage* characters_ = nullptr;
    QLabel* left_title_;
    QLabel* right_title_;
    QListWidget* left_;
    QListWidget* right_;
    QStringList right_names_;
    bool busy_ = false;
};

} // namespace

QWidget* make_relationship_editor(QWidget* parent, const QString& kind) {
    auto* editor = new RelationshipEditor(parent);
    editor->set_kind(kind);
    return editor;
}

void show_relationship_editor(QWidget* parent, const QString& kind) {
    static QPointer<RelationshipEditor> open;
    if (!open) {
        open = new RelationshipEditor(parent);
        open->setAttribute(Qt::WA_DeleteOnClose);
    }
    open->set_kind(kind);
    open->show();
    open->raise();
    open->activateWindow();
}

void show_create_character_set_options(QWidget* parent) {
    static QPointer<CreateCharacterSetOptionsDialog> open;
    if (open) {
        open->show();
        open->raise();
        open->activateWindow();
        return;
    }
    open = new CreateCharacterSetOptionsDialog(parent ? parent : main_window_widget());
    open->setAttribute(Qt::WA_DeleteOnClose);
    open->show();
    open->raise();
    open->activateWindow();
}

} // namespace az
