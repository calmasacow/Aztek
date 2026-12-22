// The Animation Layer Editor, the Anim tab beside the display layers. A row per layer, top of the stack first: the active
// dot, the name, M S L and ghost, the weight with its key button. Everything goes through animLayer and the layerEditor
// commands; the rows are rebuilt from animLayerOptions' snapshot whenever the scene moves.
#include "panels.h"

#include <QAbstractItemView>
#include <QActionGroup>
#include <QApplication>
#include <QPushButton>
#include <functional>
#include <QDialog>
#include <QDialogButtonBox>
#include <QDoubleSpinBox>
#include <QDropEvent>
#include <QFormLayout>
#include <QCheckBox>
#include <QComboBox>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QInputDialog>
#include <QJsonArray>
#include <QLabel>
#include <QMenu>
#include <QMenuBar>
#include <QPainter>
#include <QSettings>
#include <QSlider>
#include <QToolBar>
#include <QToolButton>
#include <QTreeWidget>
#include <QVBoxLayout>

#include "host.h"
#include "icons.h"

namespace az {

namespace {

QJsonObject on_layer(const QString& layer, const QJsonObject& more = QJsonObject()) {
    QJsonObject call = more;
    call["args"] = QJsonArray{layer};
    call["edit"] = true;
    return call;
}

QJsonObject flag(const char* name, const QJsonValue& v) {
    QJsonObject o;
    o[name] = v;
    return o;
}

// A drop on a row's middle parents; between rows moves. The list shows the top of the stack first.
class LayerTree : public QTreeWidget {
public:
    using QTreeWidget::QTreeWidget;
protected:
    void dropEvent(QDropEvent* e) override {
        auto* moved = currentItem();
        auto* at = itemAt(e->position().toPoint());
        e->setDropAction(Qt::IgnoreAction);
        e->accept();
        if (!moved || !at || moved == at) return;
        const QString layer = moved->data(0, Qt::UserRole).toString();
        const QString other = at->data(0, Qt::UserRole).toString();
        switch (dropIndicatorPosition()) {
        case QAbstractItemView::OnItem:
            exec("animLayer", on_layer(layer, flag("parent", other)));
            break;
        case QAbstractItemView::AboveItem:
            exec("animLayer", on_layer(layer, flag("moveLayerAfter", other)));
            break;
        case QAbstractItemView::BelowItem:
            exec("animLayer", on_layer(layer, flag("moveLayerBefore", other)));
            break;
        default:
            break;
        }
    }
};

QToolButton* toggle(const QString& text, bool on, const QString& tip) {
    auto* b = new QToolButton;
    b->setText(text);
    b->setCheckable(true);
    b->setChecked(on);
    b->setToolTip(tip);
    b->setFixedSize(20, 20);
    b->setAutoRaise(true);
    return b;
}

QColor ghost_colour(int index) {
    static const QColor table[] = {QColor(120, 120, 120), QColor(40, 40, 40), QColor(70, 70, 70), QColor(150, 150, 150), QColor(155, 0, 40), QColor(0, 4, 96), QColor(0, 0, 255), QColor(0, 70, 25), QColor(38, 0, 67), QColor(200, 0, 200)};
    return table[qBound(0, index, 9)];
}

} // namespace

AnimLayerEditor::AnimLayerEditor(QWidget* parent) : Panel(parent) {
    auto* lay = new QVBoxLayout(this);
    lay->setContentsMargins(0, 0, 0, 0);
    lay->setSpacing(0);
    auto* menus = new QMenuBar(this);
    menus->setNativeMenuBar(false);
    build_layers_menu(menus->addMenu("Layers"));
    build_options_menu(menus->addMenu("Options"));
    build_show_menu(menus->addMenu("Show"));
    QMenu* help = menus->addMenu("Help");
    help->addAction("Help on Animation Layers", [] { mel_action("showHelp AnimationLayers"); });
    lay->addWidget(menus);

    auto move_layer = [this](int dir) {
        const QString name = current();
        if (name.isEmpty() || name == "BaseAnimation") return;
        const QJsonArray layers = ask("animLayerOptions").toObject()["layers"].toArray();
        QStringList names;
        for (const QJsonValue& v : layers) names << v.toObject()["name"].toString();
        const int at = names.indexOf(name), to = at + dir;
        if (at < 0 || to < 0 || to >= names.size()) return;
        exec("animLayer", on_layer(name, flag(dir < 0 ? "moveLayerBefore" : "moveLayerAfter", names[to])));
        Host::get()->poke();
    };
    auto* bar = new QWidget(this);
    auto* bl = new QHBoxLayout(bar);
    bl->setContentsMargins(2, 1, 2, 1);
    bl->setSpacing(1);
    auto tool = [bar, bl](const char* ic, const QString& tip, std::function<void()> fn) {
        auto* b = new QToolButton(bar);
        b->setFixedSize(23, 23);
        b->setIcon(icon(ic));
        b->setIconSize(QSize(20, 20));
        b->setAutoRaise(true);
        b->setToolTip(tip);
        QObject::connect(b, &QToolButton::clicked, fn);
        bl->addWidget(b);
        return b;
    };
    tool("animZeroKey", "Zero Key Layer", [this] { zero_key(); });
    tool("animZeroWeight", "Zero Weight and Key Layer", [this] {
        const QString layer = current();
        if (layer.isEmpty() || layer == "BaseAnimation") return;
        exec("animLayer", on_layer(layer, flag("weight", 0.0)));
        key_weight(layer);
    });
    tool("animFullWeight", "Set Weight to 1.0 and Key Layer", [this] {
        const QString layer = current();
        if (layer.isEmpty() || layer == "BaseAnimation") return;
        exec("animLayer", on_layer(layer, flag("weight", 1.0)));
        key_weight(layer);
    });
    bl->addStretch(1);
    tool("moveUp", "Move selection up in list", [move_layer] { move_layer(-1); });
    tool("moveDown", "Move selection down in list", [move_layer] { move_layer(1); });
    tool("newLayerEmpty", "Create Empty Layer", [this] { create(false, false); });
    tool("newLayerSelected", "Create Layer from Selected", [this] { create(true, false); });
    lay->addWidget(bar);

    list_ = new LayerTree(this);
    list_->setColumnCount(1);
    list_->setHeaderHidden(true);
    list_->setIndentation(12);
    list_->setDragDropMode(QAbstractItemView::InternalMove);
    list_->setSelectionMode(QAbstractItemView::ExtendedSelection);
    list_->setContextMenuPolicy(Qt::CustomContextMenu);
    lay->addWidget(list_, 1);
    // The reference's weight controls under the tree.
    auto* weight_row = new QWidget(this);
    auto* wl = new QHBoxLayout(weight_row);
    wl->setContentsMargins(2, 2, 2, 2);
    wl->setSpacing(2);
    wl->addWidget(new QLabel("Weight", weight_row));
    weight_spin_ = new QDoubleSpinBox(weight_row);
    weight_spin_->setObjectName("AnimLayerTabWeightField");
    weight_spin_->setRange(0.0, 1.0);
    weight_spin_->setDecimals(3);
    weight_spin_->setSingleStep(0.01);
    weight_spin_->setButtonSymbols(QAbstractSpinBox::NoButtons);
    weight_spin_->setFixedSize(40, 21);
    weight_spin_->setToolTip("Weight");
    weight_spin_->setContextMenuPolicy(Qt::NoContextMenu);
    if (auto* line = weight_spin_->findChild<QLineEdit*>()) line->setContextMenuPolicy(Qt::NoContextMenu);
    wl->addWidget(weight_spin_);
    weight_slider_ = new QSlider(Qt::Horizontal, weight_row);
    weight_slider_->setObjectName("AnimLayerTabWeightSlider");
    weight_slider_->setRange(0, 100);
    weight_slider_->setFixedWidth(147);
    weight_slider_->setFixedHeight(15);
    wl->addWidget(weight_slider_);
    auto* weight_key = new QToolButton(weight_row);
    weight_key->setObjectName("AnimLayerTabWeightButton");
    weight_key->setText("K");
    weight_key->setToolTip("Key the weight");
    weight_key->setFixedSize(19, 26);
    wl->addWidget(weight_key);
    wl->addStretch(1);
    lay->addWidget(weight_row);
    auto set_weight = [this](double v) {
        const QString layer = current();
        if (layer.isEmpty() || layer == "BaseAnimation") return;
        weight_pending_layer_ = layer;
        weight_pending_value_ = v;
        weight_pending_time_ = ask("currentTime", QJsonObject{{"query", true}}).toDouble();
        exec_quiet("animLayer", on_layer(layer, flag("weight", v)));
        Host::get()->poke();
    };
    connect(weight_slider_, &QSlider::valueChanged, this, [this, set_weight](int v) {
        if (updating_) return;
        const QSignalBlocker block(weight_spin_);
        weight_spin_->setValue(v / 100.0);
        set_weight(v / 100.0);
    });
    connect(weight_slider_, &QSlider::sliderReleased, this, [this, set_weight] { set_weight(weight_slider_->value() / 100.0); });
    connect(weight_spin_, &QDoubleSpinBox::editingFinished, this, [this, set_weight] { set_weight(weight_spin_->value()); });
    connect(weight_key, &QToolButton::clicked, this, [this] {
        key_weight(current());
        weight_pending_layer_.clear();
        update_weight();
    });
    connect(list_, &QTreeWidget::currentItemChanged, this, [this] { update_weight(); });
    connect(list_, &QTreeWidget::itemSelectionChanged, this, [this] {
        if (updating_) return;
        QSet<QString> picked;
        for (auto* it : list_->selectedItems()) picked.insert(it->data(0, Qt::UserRole).toString());
        const QJsonArray layers = ask("animLayerOptions").toObject()["layers"].toArray();
        for (const auto& v : layers) {
            const QString name = v.toObject()["name"].toString();
            const bool on = picked.contains(name);
            if (v.toObject()["selected"].toBool() != on) exec_quiet("animLayer", on_layer(name, QJsonObject{{"selected", on}, {"preferred", on}}));
        }
        Host::get()->poke();
    });
    connect(list_, &QWidget::customContextMenuRequested, this, [this](const QPoint& at) {
        QMenu m;
        build_layers_menu(&m);
        m.exec(list_->viewport()->mapToGlobal(at));
    });
    connect(list_, &QTreeWidget::itemCollapsed, this, [this](QTreeWidgetItem* it) {
        if (!QSettings().value("animLayers/selectOnCollapse", true).toBool()) return;
        for (QTreeWidgetItemIterator i(it); *i; ++i) {
            if (*i == it) continue;
            (*i)->setSelected(true);
        }
    });
    schedule();
}

QString AnimLayerEditor::current() const {
    auto* it = list_->currentItem();
    return it ? it->data(0, Qt::UserRole).toString() : QString();
}

void AnimLayerEditor::create(bool from_selected, bool override_mode) {
    QSettings prefs;
    QJsonObject call;
    if (from_selected) call["addSelectedObjects"] = true;
    if (override_mode) call["override"] = true;
    call["passthrough"] = prefs.value("animLayers/passthrough", true).toBool();
    call["rotationAccumulationMode"] = prefs.value("animLayers/byLayer", false).toBool() ? 1 : 0;
    call["scaleAccumulationMode"] = prefs.value("animLayers/scaleAdditive", false).toBool() ? 0 : 1;
    const QString made = exec("animLayer", call).toString();
    if (made.isEmpty()) return;
    if (prefs.value("animLayers/insertAfter", false).toBool() && !current().isEmpty() && current() != "BaseAnimation")
        exec("animLayer", on_layer(made, flag("moveLayerAfter", current())));
    if (prefs.value("animLayers/makeCurrent", true).toBool()) {
        const QJsonArray layers = ask("animLayerOptions").toObject()["layers"].toArray();
        for (const auto& v : layers) {
            const QString name = v.toObject()["name"].toString();
            exec_quiet("animLayer", on_layer(name, QJsonObject{{"selected", name == made}, {"preferred", name == made}}));
        }
    }
    Host::get()->poke();
}

void AnimLayerEditor::zero_key() {
    for (auto* it : list_->selectedItems()) exec("setKeyframe", QJsonObject{{"animLayer", it->data(0, Qt::UserRole).toString()}, {"identity", true}});
}

void AnimLayerEditor::key_weight(const QString& layer) {
    if (!layer.isEmpty()) exec("setKeyframe", QJsonObject{{"args", QJsonArray{layer + ".weight"}}});
}

void AnimLayerEditor::for_selected(const std::function<void(const QString&)>& f) {
    for (auto* it : list_->selectedItems()) f(it->data(0, Qt::UserRole).toString());
}

void AnimLayerEditor::merge_options() {
    QDialog d(this);
    d.setWindowTitle("Merge Layers Options");
    auto* form = new QFormLayout(&d);
    auto* to = new QComboBox;
    to->addItems({"Bottom Selected Layer", "Top Selected Layer"});
    auto* children = new QCheckBox;
    children->setChecked(true);
    auto* mode = new QComboBox;
    mode->addItems({"Automatic", "Additive", "Override"});
    auto* del = new QCheckBox;
    del->setChecked(true);
    auto* by = new QDoubleSpinBox;
    by->setRange(0.01, 1000);
    by->setValue(1);
    auto* smart = new QCheckBox;
    auto* tol = new QDoubleSpinBox;
    tol->setDecimals(4);
    tol->setValue(0.01);
    form->addRow("Merge To", to);
    form->addRow("Include Children", children);
    form->addRow("Result Layer Mode", mode);
    form->addRow("Delete Baked Layers", del);
    form->addRow("Sample By", by);
    form->addRow("Smart Bake", smart);
    form->addRow("Fidelity Keys Tolerance", tol);
    auto* box = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel);
    box->button(QDialogButtonBox::Ok)->setText("Merge");
    connect(box, &QDialogButtonBox::accepted, &d, &QDialog::accept);
    connect(box, &QDialogButtonBox::rejected, &d, &QDialog::reject);
    form->addRow(box);
    if (d.exec() != QDialog::Accepted) return;
    QJsonArray names;
    for_selected([&](const QString& n) { names.append(n); });
    exec("animLayerMerge", QJsonObject{{"args", names}, {"mergeTo", to->currentIndex() ? "top" : "bottom"}, {"includeChildren", children->isChecked()}, {"resultLayerMode", mode->currentText().toLower()}, {"deleteBaked", del->isChecked()}, {"sampleBy", by->value()}, {"smart", smart->isChecked()}, {"fidelity", tol->value()}});
}

void AnimLayerEditor::build_layers_menu(QMenu* m) {
    m->addAction("Create Empty Layer", this, [this] { create(false, false); });
    m->addAction("Create Layer from Selected", this, [this] { create(true, false); });
    m->addAction("Create Override Layer", this, [this] { create(false, true); });
    m->addAction("Create Override Layer from Selected", this, [this] { create(true, true); });
    QMenu* create_options = m->addMenu("Create Layer Options");
    QSettings prefs;
    auto create_pref = [create_options](const char* label, const char* key, bool def) {
        QAction* a = create_options->addAction(label);
        a->setCheckable(true);
        a->setChecked(QSettings().value(key, def).toBool());
        const QString k = key;
        QObject::connect(a, &QAction::toggled, [k](bool on) { QSettings().setValue(k, on); });
        return a;
    };
    create_pref("Passthrough (Override Only)", "animLayers/passthrough", true);
    create_options->addSeparator();
    auto* rotation = new QActionGroup(create_options);
    for (auto [label, by_layer] : {std::pair{"Rotation Accumulation By Component", false}, {"Rotation Accumulation By Layer", true}}) {
        QAction* a = create_options->addAction(label);
        a->setCheckable(true);
        a->setChecked(QSettings().value("animLayers/byLayer", false).toBool() == by_layer);
        rotation->addAction(a);
        QObject::connect(a, &QAction::triggered, [by_layer] { QSettings().setValue("animLayers/byLayer", by_layer); });
    }
    create_options->addSeparator();
    auto* scale = new QActionGroup(create_options);
    for (auto [label, additive] : {std::pair{"Scale Accumulation Multiply", false}, {"Scale Accumulation Additive", true}}) {
        QAction* a = create_options->addAction(label);
        a->setCheckable(true);
        a->setChecked(QSettings().value("animLayers/scaleAdditive", false).toBool() == additive);
        scale->addAction(a);
        QObject::connect(a, &QAction::triggered, [additive] { QSettings().setValue("animLayers/scaleAdditive", additive); });
    }
    m->addSeparator();
    m->addAction("Add Selected Objects", this, [this] { for_selected([](const QString& n) { exec("animLayer", on_layer(n, flag("addSelectedObjects", true))); }); });
    m->addAction("Remove Selected Objects", this, [this] { for_selected([](const QString& n) { exec("animLayer", on_layer(n, flag("removeSelectedObjects", true))); }); });
    m->addAction("Extract Selected Objects", this, [] { exec("layerEditorExtractObjects"); });
    m->addAction("Move Selected Objects to New Layer", this, [] { exec("layerEditorMoveToNewLayer"); });
    m->addAction("Select Objects", this, [] { exec("layerEditorSelectObjects"); });
    m->addSeparator();
    m->addAction("Duplicate Layer", this, [] { exec("layerEditorCopyLayer"); });
    m->addAction("Duplicate Layer (No Animation)", this, [] { exec("layerEditorCopyLayer", flag("noAnimation", true)); });
    m->addSeparator();
    m->addAction("Merge Layers", this, [this] {
        QJsonArray names;
        for_selected([&](const QString& n) { names.append(n); });
        exec("animLayerMerge", QJsonObject{{"args", names}});
    });
    m->addAction("Merge Layers Options...", this, [this] { merge_options(); });
    m->addSeparator();
    m->addAction("Extract Non-Layered Animation for Selected Objects", this, [] { exec("layerEditorExtractNonLayered"); });
    m->addAction("Extract Non-Layered Animation for All Objects", this, [] { exec("layerEditorExtractNonLayered", flag("all", true)); });
    m->addSeparator();
    m->addAction("Select All", this, [this] { list_->selectAll(); });
    m->addAction("Select Branch", this, [this] {
        const QString name = current();
        if (name.isEmpty()) return;
        const QJsonArray layers = ask("animLayerOptions").toObject()["layers"].toArray();
        QSet<QString> branch{name};
        for (bool added = true; added;) {
            added = false;
            for (const QJsonValue& v : layers) {
                const QJsonObject l = v.toObject();
                if (branch.contains(l["parent"].toString()) && !branch.contains(l["name"].toString())) {
                    branch.insert(l["name"].toString());
                    added = true;
                }
            }
        }
        for (const QJsonValue& v : layers) {
            const QString n = v.toObject()["name"].toString();
            const bool on = branch.contains(n);
            if (v.toObject()["selected"].toBool() != on) exec_quiet("animLayer", on_layer(n, QJsonObject{{"selected", on}, {"preferred", on}}));
        }
        Host::get()->poke();
    });
    m->addAction("Select Layer Node", this, [this] { for_selected([](const QString& n) { exec("select", QJsonObject{{"args", QJsonArray{n}}}); }); });
    m->addSeparator();
    QAction* export_layer = m->addAction("Export Layer...");
    export_layer->setEnabled(false);
    export_layer->setToolTip("Not in Aztek yet.");
    QAction* export_branch = m->addAction("Export Branch...");
    export_branch->setEnabled(false);
    export_branch->setToolTip("Not in Aztek yet.");
    m->addSeparator();
    QAction* membership = m->addAction("Membership");
    membership->setEnabled(false);
    membership->setToolTip("Not in Aztek yet.");
    m->addAction("Attribute Editor", this, [this] {
        for_selected([](const QString& n) {
            exec("select", QJsonObject{{"args", QJsonArray{n}}, {"replace", true}});
            mel_action("AttributeEditor");
        });
    });
    m->addSeparator();
    m->addAction("Delete", this, [this] { for_selected([](const QString& n) { if (n != "BaseAnimation") exec("delete", QJsonObject{{"args", QJsonArray{n}}}); }); });
    m->addAction("Empty", this, [] { exec("layerEditorEmpty"); });
    m->addAction("Delete Empty Layers", this, [] { exec("layerEditorDeleteEmpty"); });
    m->addSeparator();
    auto* mode = m->addMenu("Layer Mode");
    mode->addAction("Additive", this, [this] { for_selected([](const QString& n) { exec("animLayer", on_layer(n, flag("override", false))); }); });
    mode->addAction("Override", this, [this] { for_selected([](const QString& n) { exec("animLayer", on_layer(n, QJsonObject{{"override", true}, {"passthrough", false}})); }); });
    mode->addAction("Passthrough", this, [this] { for_selected([](const QString& n) { exec("animLayer", on_layer(n, QJsonObject{{"override", true}, {"passthrough", true}})); }); });
    auto* rot = m->addMenu("Rotation Accumulation");
    rot->addAction("By Component", this, [this] { for_selected([](const QString& n) { exec("animLayer", on_layer(n, flag("rotationAccumulationMode", 0))); }); });
    rot->addAction("By Layer", this, [this] { for_selected([](const QString& n) { exec("animLayer", on_layer(n, flag("rotationAccumulationMode", 1))); }); });
    auto* sc = m->addMenu("Scale Accumulation");
    sc->addAction("Multiply", this, [this] { for_selected([](const QString& n) { exec("animLayer", on_layer(n, flag("scaleAccumulationMode", 1))); }); });
    sc->addAction("Additive", this, [this] { for_selected([](const QString& n) { exec("animLayer", on_layer(n, flag("scaleAccumulationMode", 0))); }); });
    m->addSeparator();
    QAction* package = m->addAction("Package into Assets");
    package->setEnabled(false);
    package->setToolTip("Not in Aztek yet.");
}

void AnimLayerEditor::build_options_menu(QMenu* m) {
    auto* keys = new QActionGroup(m);
    const int mode = ask("animLayerOptions").toObject()["keyMode"].toInt(2);
    const struct { const char* label; const char* word; int index; } modes[] = {{"Key in Selected Layer(s)", "selected", 0}, {"Key in Last Active Layer(s)", "active", 1}, {"Hybrid", "hybrid", 2}};
    for (const auto& k : modes) {
        auto* a = m->addAction(k.label);
        a->setCheckable(true);
        a->setChecked(mode == k.index);
        keys->addAction(a);
        const QString word = k.word;
        connect(a, &QAction::triggered, this, [word] { exec("animLayerOptions", flag("keyMode", word)); });
    }
    m->addSeparator();
    QSettings prefs;
    const auto pref = [&](const char* label, const char* key, bool def) {
        auto* a = m->addAction(label);
        a->setCheckable(true);
        a->setChecked(prefs.value(key, def).toBool());
        const QString k = key;
        connect(a, &QAction::toggled, this, [k](bool on) { QSettings().setValue(k, on); });
        return a;
    };
    pref("Make New Layers Current", "animLayers/makeCurrent", true);
    pref("Insert New Layers After Current", "animLayers/insertAfter", false);
    pref("Select Children Under Collapsed Parent", "animLayers/selectOnCollapse", true);
    m->addSeparator();
    auto* lock = m->addAction("Lock Muted Layers");
    lock->setCheckable(true);
    lock->setChecked(ask("animLayerOptions").toObject()["lockMuted"].toBool());
    connect(lock, &QAction::toggled, this, [](bool on) { exec("animLayerOptions", flag("lockMuted", on)); });
    QAction* lock_curves = m->addAction("Template Curves of Locked Layers");
    lock_curves->setCheckable(true);
    lock_curves->setEnabled(false);
    lock_curves->setToolTip("Not in Aztek yet.");
    m->addSeparator();
    QAction* right = m->addAction("Buttons on Right");
    right->setCheckable(true);
    right->setEnabled(false);
    right->setToolTip("Not in Aztek yet.");
    pref("Reverse Layer Stack", "animLayers/reverse", false);
    m->addSeparator();
    for (const char* label : {"Auto ghost selected objects", "Auto ghost objects in layer", "Turn on ghosts manually"}) {
        QAction* a = m->addAction(label);
        a->setCheckable(true);
        a->setEnabled(false);
        a->setToolTip("Not in Aztek yet.");
    }
}

void AnimLayerEditor::build_show_menu(QMenu* m) {
    auto* which = new QActionGroup(m);
    auto* all = m->addAction("All Layers");
    auto* affected = m->addAction("All Affected Layers");
    all->setCheckable(true);
    affected->setCheckable(true);
    all->setChecked(true);
    which->addAction(all);
    which->addAction(affected);
    connect(affected, &QAction::toggled, this, [this](bool on) { only_affected_ = on; schedule(); });
    auto* other = m->addMenu("Other Animation Tools");
    auto* tools = new QActionGroup(other);
    const struct { const char* label; const char* word; } filters[] = {{"All Affecting", "allAffecting"}, {"Active", "active"}, {"Selected", "selected"}, {"Active and Selected", "activeAndSelected"}};
    for (const auto& x : filters) {
        auto* a = other->addAction(x.label);
        a->setCheckable(true);
        a->setChecked(QString(x.word) == "allAffecting");
        tools->addAction(a);
        const QString word = x.word;
        connect(a, &QAction::triggered, this, [word] { exec("animLayerOptions", flag("showFilter", word)); });
    }
}

QWidget* AnimLayerEditor::make_row(const QJsonObject& l) {
    const QString name = l["name"].toString();
    const bool base = l["base"].toBool();
    auto* row = new QWidget;
    auto* h = new QHBoxLayout(row);
    h->setContentsMargins(2, 0, 2, 0);
    h->setSpacing(1);
    auto icon_toggle = [row](const char* ic, bool on, const QString& tip) {
        auto* b = new QToolButton(row);
        b->setCheckable(true);
        b->setChecked(on);
        b->setIcon(icon(ic));
        b->setIconSize(QSize(15, 15));
        b->setFixedSize(18, 18);
        b->setAutoRaise(true);
        b->setToolTip(tip);
        return b;
    };
    auto spacer = [&] {
        auto* w = new QWidget(row);
        w->setFixedSize(18, 18);
        h->addWidget(w, 0, Qt::AlignVCenter);
    };
    // The reference's row: lock, solo and mute on the left, the layer name, then the ghost button and the
    // active/affected octagon at the right. The base layer has no solo or mute; the top layer has no ghost.
    auto* lock = icon_toggle("animLayerLock", l["lock"].toBool(), "Lock Layer");
    connect(lock, &QToolButton::toggled, this, [name](bool now) { exec("animLayer", on_layer(name, flag("lock", now))); });
    h->addWidget(lock, 0, Qt::AlignVCenter);
    if (base) {
        spacer();
        spacer();
    } else {
        auto* solo = icon_toggle("animLayerSolo", l["solo"].toBool(), "Solo Layer");
        connect(solo, &QToolButton::toggled, this, [name](bool now) { exec("animLayer", on_layer(name, flag("solo", now))); });
        h->addWidget(solo, 0, Qt::AlignVCenter);
        auto* mute = icon_toggle("animLayerMute", l["mute"].toBool(), "Mute Layer");
        connect(mute, &QToolButton::toggled, this, [name](bool now) { exec("animLayer", on_layer(name, flag("mute", now))); });
        h->addWidget(mute, 0, Qt::AlignVCenter);
    }
    const bool topmost = !base && name == top_layer_;
    if (topmost) {
        spacer();
    } else {
        auto* ghost = new QToolButton(row);
        ghost->setCheckable(true);
        ghost->setChecked(l["ghost"].toBool());
        ghost->setFixedSize(18, 18);
        ghost->setIconSize(QSize(16, 16));
        ghost->setAutoRaise(true);
        ghost->setToolTip("Ghost/Color Layer");
        const QColor gc = ghost_colour(l["ghostColor"].toInt());
        QPixmap pm(16, 16);
        pm.fill(Qt::transparent);
        QPainter gp(&pm);
        QPolygonF octagon({{8, 1}, {13, 3}, {15, 8}, {13, 13}, {8, 15}, {3, 13}, {1, 8}, {3, 3}});
        if (l["ghost"].toBool()) {
            gp.setBrush(gc);
            gp.setPen(QPen(gc.darker(180), 1));
            gp.drawPolygon(octagon);
        } else {
            gp.setBrush(Qt::NoBrush);
            gp.setPen(QPen(QColor(120, 120, 120), 1.4));
            gp.drawPolygon(octagon);
        }
        gp.end();
        ghost->setIcon(QIcon(pm));
        connect(ghost, &QToolButton::toggled, this, [name](bool now) { exec("animLayer", on_layer(name, flag("ghost", now))); });
        ghost->setContextMenuPolicy(Qt::CustomContextMenu);
        connect(ghost, &QWidget::customContextMenuRequested, this, [name] {
            bool ok = false;
            int c = QInputDialog::getInt(nullptr, "Ghost Colour", "Colour index", 5, 0, 31, 1, &ok);
            if (ok) exec("animLayer", on_layer(name, flag("ghostColor", c)));
        });
        h->addWidget(ghost, 0, Qt::AlignVCenter);
    }
    h->addStretch(1);
    auto* label = new QLabel(name);
    label->setMinimumWidth(40);
    label->setAlignment(Qt::AlignCenter);
    if (l["selected"].toBool()) label->setStyleSheet("color: palette(highlighted-text);");
    QString mode = l["override"].toBool() ? (l["passthrough"].toBool() ? "Override, passthrough" : "Override") : "Additive";
    label->setToolTip(base ? "The base animation" : mode + QString(", %1 channels").arg(l["channels"].toInt()));
    h->addWidget(label, 0, Qt::AlignVCenter);
    h->addStretch(1);
    auto* ornament = new QLabel(row);
    ornament->setFixedSize(14, 14);
    QPixmap op(14, 14);
    op.fill(Qt::transparent);
    const QColor oc = l["selected"].toBool() ? QColor(63, 209, 74)
                    : (l["affected"].toBool() || (base && !top_layer_.isEmpty())) ? QColor(217, 68, 63)
                    : l["active"].toBool() ? QColor(63, 209, 74)
                    : QColor(Qt::transparent);
    if (oc.alpha() > 0) {
        QPainter pp(&op);
        pp.setBrush(oc);
        pp.setPen(QPen(oc.darker(160), 1));
        pp.drawPolygon(QPolygonF({{7, 1}, {12, 3}, {13, 7}, {12, 11}, {7, 13}, {2, 11}, {1, 7}, {2, 3}}));
    }
    ornament->setPixmap(op);
    h->addWidget(ornament, 0, Qt::AlignVCenter);
    return row;
}

void AnimLayerEditor::refresh() {
    const QJsonObject info = ask("animLayerOptions").toObject();
    const QJsonArray layers = info["layers"].toArray();
    // The sliders are being dragged: their own row is up to date, and rebuilding would drop the grab.
    if (auto* s = qobject_cast<QSlider*>(QApplication::focusWidget()); s && s->isSliderDown()) return;
    updating_ = true;
    const QString was = current();
    list_->clear();
    QHash<QString, QTreeWidgetItem*> items;
    const bool reverse = QSettings().value("animLayers/reverse", false).toBool();
    // The stack reads top down: later layers first, unless reversed. Parents exist before their children either way.
    QList<QJsonObject> rows;
    for (const auto& v : layers) rows.append(v.toObject());
    QList<QTreeWidgetItem*> tops;
    for (const auto& l : rows) {
        if (only_affected_ && !l["active"].toBool() && !l["affected"].toBool() && !l["base"].toBool()) continue;
        auto* it = new QTreeWidgetItem;
        it->setData(0, Qt::UserRole, l["name"].toString());
        items[l["name"].toString()] = it;
        auto* up = items.value(l["parent"].toString());
        if (up && !up->data(0, Qt::UserRole + 1).toBool()) {
            if (reverse) up->addChild(it);
            else up->insertChild(0, it);
        } else if (reverse) {
            tops.append(it);
        } else {
            tops.prepend(it);
        }
        if (l["base"].toBool()) it->setData(0, Qt::UserRole + 1, true);
    }
    list_->addTopLevelItems(tops);
    top_layer_.clear();
    for (int i = 0; i < list_->topLevelItemCount(); ++i) {
        QTreeWidgetItem* it = list_->topLevelItem(i);
        if (!it->data(0, Qt::UserRole + 1).toBool()) {
            top_layer_ = it->data(0, Qt::UserRole).toString();
            break;
        }
    }
    for (const auto& l : rows) {
        auto* it = items.value(l["name"].toString());
        if (!it) continue;
        it->setSizeHint(0, QSize(0, 24));
        if (l["base"].toBool()) it->setFlags(it->flags() & ~Qt::ItemIsDragEnabled);
        list_->setItemWidget(it, 0, make_row(l));
        it->setExpanded(!l["collapse"].toBool());
        it->setSelected(l["selected"].toBool());
        if (l["name"].toString() == was) list_->setCurrentItem(it, 0, QItemSelectionModel::NoUpdate);
    }
    updating_ = false;
    if (!list_->currentItem()) {
        for (const auto& l : rows) {
            if (!l["selected"].toBool()) continue;
            if (auto* it = items.value(l["name"].toString())) {
                list_->setCurrentItem(it, 0, QItemSelectionModel::NoUpdate);
                break;
            }
        }
    }
    update_weight();
}

void AnimLayerEditor::update_weight() {
    if (!weight_slider_ || !weight_spin_) return;
    const QString name = current();
    QJsonObject found;
    for (const QJsonValue& v : ask("animLayerOptions").toObject()["layers"].toArray())
        if (v.toObject()["name"].toString() == name) found = v.toObject();
    const bool editable = !name.isEmpty() && !found["base"].toBool();
    weight_slider_->setEnabled(editable);
    weight_spin_->setEnabled(editable);
    if (found.isEmpty()) return;
    const double now = ask("currentTime", QJsonObject{{"query", true}}).toDouble();
    if (!weight_pending_layer_.isEmpty() && (name != weight_pending_layer_ || qAbs(now - weight_pending_time_) > 1e-6))
        weight_pending_layer_.clear();
    double weight = found["weight"].toDouble(1.0);
    if (name == weight_pending_layer_ && weight_pending_value_ >= 0.0) weight = weight_pending_value_;
    const QSignalBlocker b1(weight_slider_), b2(weight_spin_);
    weight_slider_->setValue(qRound(weight * 100));
    weight_spin_->setValue(weight);
    if (found["weightKey"].toBool()) weight_spin_->setStyleSheet("background: #cd2222; color: white");
    else if (found["weightAnimated"].toBool()) weight_spin_->setStyleSheet("background: #dd727a; color: black");
    else weight_spin_->setStyleSheet(QString());
}

} // namespace az
