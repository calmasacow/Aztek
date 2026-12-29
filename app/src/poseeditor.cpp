#include "poseeditor.h"
#include "host.h"
#include <QCheckBox>
#include <QComboBox>
#include <QDialog>
#include <QDialogButtonBox>
#include <QDoubleSpinBox>
#include <QFileDialog>
#include <QFormLayout>
#include <QHeaderView>
#include <QInputDialog>
#include <QLabel>
#include <QLineEdit>
#include <QMenu>
#include <QMenuBar>
#include <QPainter>
#include <QPushButton>
#include <QSplitter>
#include <QStackedWidget>
#include <QStyledItemDelegate>
#include <QToolButton>
#include <QTreeWidget>
#include <QVBoxLayout>

namespace az {

namespace {

enum Column { Name, Weight, Edit, Type, Enabled };
enum Data { Interpolator = Qt::UserRole, Pose, Index, Value };
const QStringList TYPES{"Swing and Twist", "Swing", "Twist"};

// How much of a pose there is, as a bar with its number.
class WeightBar : public QStyledItemDelegate {
public:
    using QStyledItemDelegate::QStyledItemDelegate;
    void paint(QPainter* p, const QStyleOptionViewItem& o, const QModelIndex& i) const override {
        QStyleOptionViewItem empty = o;
        initStyleOption(&empty, i);
        empty.text.clear();
        QStyledItemDelegate::paint(p, empty, QModelIndex());
        if (!i.data(Data::Value).isValid()) return;
        const double w = i.data(Data::Value).toDouble();
        const QRect r = o.rect.adjusted(3, 3, -3, -3);
        p->save();
        p->fillRect(r, o.palette.color(QPalette::Base).darker(115));
        p->fillRect(QRect(r.left(), r.top(), int(r.width() * qBound(0.0, w, 1.0)), r.height()), QColor(82, 133, 166));
        p->setPen(o.palette.color(QPalette::Text));
        p->drawText(r, Qt::AlignCenter, QString::number(w, 'f', 3));
        p->restore();
    }
};

QJsonObject on(const QString& interpolator, QJsonObject call) {
    call["args"] = QJsonArray{interpolator};
    return call;
}

void keep(const QString& key, const QStringList& values) {
    if (values.isEmpty()) exec_quiet("optionVar", QJsonObject{{"remove", key}});
    else exec_quiet("optionVar", QJsonObject{{"stringValue", QJsonArray{key, values.join(',')}}});
}

} // namespace

PoseEditor::PoseEditor(QWidget* parent) : Panel(parent) {
    auto* root = new QVBoxLayout(this);
    root->setContentsMargins(0, 0, 0, 0);
    root->setSpacing(2);
    auto* menus = new QMenuBar(this);
    menus->setNativeMenuBar(false);
    build_menus(menus);
    root->addWidget(menus);

    auto* bar = new QHBoxLayout();
    bar->setContentsMargins(6, 2, 6, 2);
    auto button = [&](const char* text, const char* tip, std::function<void()> fn) {
        auto* b = new QPushButton(text, this);
        b->setToolTip(tip);
        connect(b, &QPushButton::clicked, this, fn);
        bar->addWidget(b);
    };
    button("Create Pose Interpolator", "From the selected joints.", [] { exec("createPoseInterpolator"); });
    button("Add Pose", "The drivers as they are now, as a new pose of the picked pose interpolator.", [this] { add_pose(); });
    button("Update Pose", "Stores the drivers as they are now in the picked poses.", [this] { on_poses("updatePose"); });
    button("Go to Pose", "Sets the drivers to the picked pose.", [this] { on_poses("goToPose"); });
    bar->addStretch(1);
    root->addLayout(bar);

    auto* split = new QSplitter(Qt::Vertical, this);
    tree_ = new QTreeWidget(split);
    tree_->setHeaderLabels({"Pose", "Weight", "Edit", "Type", "Enabled"});
    tree_->setSelectionMode(QAbstractItemView::ExtendedSelection);
    tree_->setContextMenuPolicy(Qt::CustomContextMenu);
    tree_->setItemDelegateForColumn(Weight, new WeightBar(tree_));
    tree_->header()->setStretchLastSection(false);
    tree_->header()->setSectionResizeMode(Name, QHeaderView::Stretch);
    tree_->setColumnWidth(Weight, 130);
    tree_->setColumnWidth(Edit, 50);
    tree_->setColumnWidth(Type, 130);
    tree_->setColumnWidth(Enabled, 66);
    connect(tree_, &QTreeWidget::itemSelectionChanged, this, [this] {
        if (loading_) return;
        remember_selection();
        show_settings();
    });
    connect(tree_, &QTreeWidget::itemDoubleClicked, this, [this](QTreeWidgetItem* i, int column) {
        if (column == Name && i->parent()) on_poses("goToPose");
    });
    connect(tree_, &QWidget::customContextMenuRequested, this, [this](const QPoint& at) {
        QMenu m(this);
        fill_edit_menu(&m);
        m.exec(tree_->viewport()->mapToGlobal(at));
    });
    split->addWidget(tree_);

    settings_ = new QStackedWidget(split);
    auto* none = new QLabel("Pick a pose interpolator or a pose to see its settings.", settings_);
    none->setAlignment(Qt::AlignCenter);
    settings_->addWidget(none);
    auto page = [this] {
        auto* w = new QWidget(settings_);
        auto* f = new QFormLayout(w);
        f->setContentsMargins(10, 6, 10, 6);
        settings_->addWidget(w);
        return f;
    };
    using Rows = QList<std::function<void(const QJsonObject&)>>;
    auto check = [this](QFormLayout* f, Rows& rows, const char* label, const char* key, const QString& attr) {
        auto* c = new QCheckBox(label, f->parentWidget());
        f->addRow(QString(), c);
        connect(c, &QCheckBox::toggled, this, [this, attr](bool v) { set_plug(attr, v); });
        rows << [c, k = QString(key)](const QJsonObject& o) { c->setChecked(o[k].toVariant().toBool()); };
    };
    auto combo = [this](QFormLayout* f, Rows& rows, const char* label, const char* key, const QString& attr, const QStringList& items) {
        auto* c = new QComboBox(f->parentWidget());
        c->addItems(items);
        f->addRow(label, c);
        connect(c, &QComboBox::activated, this, [this, attr](int v) { set_plug(attr, v); });
        rows << [c, k = QString(key)](const QJsonObject& o) { c->setCurrentIndex(o[k].toInt()); };
    };
    auto number = [this](QFormLayout* f, Rows& rows, const char* label, const char* key, const QString& attr, double hi, double step) {
        auto* s = new QDoubleSpinBox(f->parentWidget());
        s->setRange(0.0, hi);
        s->setDecimals(3);
        s->setSingleStep(step);
        s->setKeyboardTracking(false);
        f->addRow(label, s);
        connect(s, &QDoubleSpinBox::valueChanged, this, [this, attr](double v) { set_plug(attr, v); });
        rows << [s, k = QString(key)](const QJsonObject& o) { if (!s->hasFocus()) s->setValue(o[k].toDouble()); };
    };
    QFormLayout* f = page();
    auto* drivers = new QLabel(f->parentWidget());
    drivers->setTextInteractionFlags(Qt::TextSelectableByMouse);
    f->addRow("Drivers", drivers);
    interpolator_rows_ << [drivers](const QJsonObject& o) {
        QStringList names;
        for (const QJsonValue& v : o["drivers"].toArray()) names << v.toString();
        drivers->setText(names.join(", "));
    };
    combo(f, interpolator_rows_, "Interpolation", "interpolation", "interpolation", {"Linear", "Gaussian"});
    combo(f, interpolator_rows_, "Twist Axis", "twistAxis", "driver[0].driverTwistAxis", {"X Axis", "Y Axis", "Z Axis"});
    number(f, interpolator_rows_, "Regularization", "regularization", "regularization", 100.0, 0.01);
    number(f, interpolator_rows_, "Output Smoothing", "outputSmoothing", "outputSmoothing", 1.0, 0.05);
    check(f, interpolator_rows_, "Allow Negative Weights", "allowNegativeWeights", "allowNegativeWeights");
    check(f, interpolator_rows_, "Enable Rotation", "enableRotation", "enableRotation");
    check(f, interpolator_rows_, "Enable Translation", "enableTranslation", "enableTranslation");
    f = page();
    combo(f, pose_rows_, "Type", "type", "poseType", TYPES);
    check(f, pose_rows_, "Enabled", "enabled", "isEnabled");
    check(f, pose_rows_, "Independent", "independent", "isIndependent");
    number(f, pose_rows_, "Pose Falloff", "falloff", "poseFalloff", 100.0, 0.05);
    number(f, pose_rows_, "Rotation Falloff", "rotationFalloff", "poseRotationFalloff", 360.0, 5.0);
    number(f, pose_rows_, "Translation Falloff", "translationFalloff", "poseTranslationFalloff", 100000.0, 0.1);
    split->addWidget(settings_);
    split->setStretchFactor(0, 3);
    split->setStretchFactor(1, 1);
    root->addWidget(split, 1);
    // Nothing is picked in an editor that is gone.
    connect(this, &QObject::destroyed, [] {
        keep("poseEditorPISelected", {});
        keep("poseEditorPosesSelected", {});
    });
}

void PoseEditor::build_menus(QMenuBar* bar) {
    QMenu* file = bar->addMenu("File");
    file->addAction("Import Poses...", this, [this] { import_poses(); });
    file->addAction("Export All...", this, [this] { export_poses(true); });
    file->addAction("Export Selection...", this, [this] { export_poses(false); });
    QMenu* create = bar->addMenu("Create");
    create->addAction("Create Pose Interpolator", this, [] { exec("createPoseInterpolator"); });
    create->addAction("Add Pose...", this, [this] { add_pose(); });
    create->addAction("Add Neutral Poses", this, [this] {
        for (const QString& i : picked_interpolators()) exec("poseInterpolator", on(i, {{"neutralPoses", true}}));
    });
    QMenu* edit = bar->addMenu("Edit");
    connect(edit, &QMenu::aboutToShow, this, [this, edit] {
        edit->clear();
        fill_edit_menu(edit);
    });
    QMenu* help = bar->addMenu("Help");
    help->addAction("Help on Pose Editor", this, [] { mel_action("showHelp PoseEditor"); });
}

void PoseEditor::fill_edit_menu(QMenu* m) {
    const QList<Picked> all = picked();
    const bool any = !all.isEmpty();
    const bool pose = std::any_of(all.begin(), all.end(), [](const Picked& p) { return !p.pose.isEmpty(); });
    auto item = [&](const char* text, bool can, std::function<void()> fn) { m->addAction(text, this, std::move(fn))->setEnabled(can); };
    item("Go to Pose", pose, [this] { on_poses("goToPose"); });
    item("Update Pose", pose, [this] { on_poses("updatePose"); });
    item("Add Pose Shape", pose, [this] { on_poses("addShape"); });
    m->addSeparator();
    item("Rename...", all.size() == 1, [this] { rename_picked(); });
    item("Mirror...", any, [this] { mirror_picked(); });
    item("Delete", any, [this] { delete_picked(); });
    m->addSeparator();
    item("Select Drivers", any, [this] {
        QJsonArray nodes;
        for (const QJsonValue& v : data_)
            if (picked_interpolators().contains(v["path"].toString()))
                for (const QJsonValue& d : v["drivers"].toArray()) nodes.append(d);
        if (!nodes.isEmpty()) exec("select", QJsonObject{{"args", nodes}});
    });
    item("Select Pose Interpolator", any, [this] { exec("select", QJsonObject{{"args", QJsonArray::fromStringList(picked_interpolators())}}); });
}

QList<PoseEditor::Picked> PoseEditor::picked() const {
    QList<Picked> out;
    for (QTreeWidgetItem* i : tree_->selectedItems()) out << Picked{i->data(0, Interpolator).toString(), i->data(0, Pose).toString(), i->data(0, Index).toInt()};
    return out;
}

QStringList PoseEditor::picked_interpolators() const {
    QStringList out;
    for (const Picked& p : picked())
        if (!out.contains(p.interpolator)) out << p.interpolator;
    // With one in the scene there is no doubt which is meant.
    if (out.isEmpty() && data_.size() == 1) out << data_[0]["path"].toString();
    return out;
}

QJsonObject PoseEditor::row_of(const Picked& p) const {
    for (const QJsonValue& v : data_) {
        if (v["path"].toString() != p.interpolator) continue;
        if (p.pose.isEmpty()) return v.toObject();
        for (const QJsonValue& q : v["poses"].toArray())
            if (q["index"].toInt() == p.index) return q.toObject();
    }
    return {};
}

void PoseEditor::remember_selection() {
    QStringList poses, nodes;
    for (const Picked& p : picked()) {
        if (!nodes.contains(p.interpolator)) nodes << p.interpolator;
        if (!p.pose.isEmpty()) poses << p.interpolator + "." + QString::number(p.index);
    }
    keep("poseEditorPISelected", nodes);
    keep("poseEditorPosesSelected", poses);
    keep("poseEditorExportSelected", nodes);
}

void PoseEditor::add_pose() {
    const QStringList nodes = picked_interpolators();
    if (nodes.isEmpty()) {
        log("// Warning: pick a pose interpolator to add the pose to //", 4);
        return;
    }
    QDialog d(this);
    d.setWindowTitle("Add Pose");
    auto* f = new QFormLayout(&d);
    auto* name = new QLineEdit(&d);
    name->setText(ask("poseInterpolator", on(nodes[0], {{"query", true}, {"queried", QJsonArray{"defaultName"}}})).toString());
    name->selectAll();
    f->addRow("Name", name);
    auto* type = new QComboBox(&d);
    type->addItems(TYPES);
    f->addRow("Type", type);
    auto* shape = new QCheckBox("Create Pose Shape", &d);
    shape->setToolTip("A blend shape target the pose drives, open for sculpting: on the selected mesh, else the one the drivers' skin moves.");
    shape->setChecked(true);
    f->addRow(QString(), shape);
    auto* box = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &d);
    connect(box, &QDialogButtonBox::accepted, &d, &QDialog::accept);
    connect(box, &QDialogButtonBox::rejected, &d, &QDialog::reject);
    f->addRow(box);
    if (d.exec() != QDialog::Accepted) return;
    for (const QString& n : nodes) {
        const QString given = name->text().trimmed();
        const QJsonValue at = exec("poseInterpolator", on(n, {{"addPose", given}, {"poseType", type->currentIndex()}}));
        if (at.isUndefined() || !shape->isChecked()) continue;
        QString made = given;
        for (const QJsonValue& v : ask("poseInterpolator", QJsonObject{{"query", true}, {"queried", QJsonArray{"listing"}}}).toArray())
            if (v["path"].toString() == n || v["name"].toString() == n)
                for (const QJsonValue& p : v["poses"].toArray())
                    if (p["index"].toInt() == at.toInt()) made = p["name"].toString();
        for (const QJsonValue& w : exec("poseInterpolator", on(n, {{"addShape", made}})).toArray()) {
            const QString plug = w.toString(), blend = plug.section(".weight[", 0, 0);
            exec("sculptTarget", QJsonObject{{"args", QJsonArray{blend}}, {"edit", true}, {"target", plug.section(".weight[", 1).chopped(1).toInt()}});
        }
    }
}

// Runs a flag that takes a pose's name on each picked pose; going to one takes the first only.
void PoseEditor::on_poses(const QString& flag) {
    bool ran = false;
    for (const Picked& p : picked()) {
        if (p.pose.isEmpty()) continue;
        exec("poseInterpolator", on(p.interpolator, {{flag, p.pose}}));
        ran = true;
        if (flag == "goToPose") break;
    }
    if (!ran) log("// Warning: pick a pose in the Pose Editor //", 4);
}

void PoseEditor::rename_picked() {
    const QList<Picked> all = picked();
    if (all.size() != 1) return;
    const Picked p = all[0];
    const QString old = p.pose.isEmpty() ? row_of(p)["name"].toString() : p.pose;
    bool ok = false;
    const QString name = QInputDialog::getText(this, "Rename", "Name:", QLineEdit::Normal, old, &ok).trimmed();
    if (!ok || name.isEmpty() || name == old) return;
    if (p.pose.isEmpty()) exec("rename", QJsonObject{{"args", QJsonArray{old, name}}});
    else exec("poseInterpolator", on(p.interpolator, {{"rename", QJsonArray{old, name}}}));
}

void PoseEditor::mirror_picked() {
    QDialog d(this);
    d.setWindowTitle("Mirror Poses");
    auto* f = new QFormLayout(&d);
    auto* axis = new QComboBox(&d);
    axis->addItems({"X", "Y", "Z"});
    f->addRow("Mirror Axis", axis);
    auto* from = new QLineEdit("left", &d);
    auto* to = new QLineEdit("right", &d);
    f->addRow("Search For", from);
    f->addRow("Replace With", to);
    auto* box = new QDialogButtonBox(&d);
    connect(box->addButton("Mirror", QDialogButtonBox::AcceptRole), &QPushButton::clicked, &d, &QDialog::accept);
    connect(box->addButton(QDialogButtonBox::Cancel), &QPushButton::clicked, &d, &QDialog::reject);
    f->addRow(box);
    if (d.exec() != QDialog::Accepted) return;
    for (const QString& n : picked_interpolators())
        exec("poseInterpolator", on(n, {{"mirror", true}, {"mirrorAxis", axis->currentText().toLower()}, {"searchFor", from->text()}, {"replaceWith", to->text()}}));
}

void PoseEditor::delete_picked() {
    const QList<Picked> all = picked();
    QStringList nodes;
    for (const Picked& p : all)
        if (p.pose.isEmpty()) nodes << p.interpolator;
    for (const Picked& p : all)
        if (!p.pose.isEmpty() && !nodes.contains(p.interpolator)) exec("poseInterpolator", on(p.interpolator, {{"deletePose", p.pose}}));
    for (const QString& n : nodes) mel("deletePoseInterpolatorNode " + quote(n));
}

void PoseEditor::export_poses(bool all) {
    const QStringList nodes = all ? QStringList() : picked_interpolators();
    if (!all && nodes.isEmpty()) {
        log("// Warning: pick pose interpolators to export //", 4);
        return;
    }
    const QString file = QFileDialog::getSaveFileName(this, "Export Poses", "poses.pose", "Pose files (*.pose)");
    if (!file.isEmpty()) exec("poseInterpolator", QJsonObject{{"args", QJsonArray::fromStringList(nodes)}, {"export", file}});
}

void PoseEditor::import_poses() {
    const QString file = QFileDialog::getOpenFileName(this, "Import Poses", QString(), "Pose files (*.pose)");
    if (!file.isEmpty()) exec("poseInterpolator", QJsonObject{{"import", file}});
}

// A setting changed below the tree: on every pose or interpolator picked.
void PoseEditor::set_plug(const QString& attr, const QJsonValue& v) {
    if (loading_) return;
    const bool pose = settings_->currentIndex() == 2;
    QJsonArray args;
    for (const Picked& p : picked())
        if (pose != p.pose.isEmpty()) args.append(pose ? QString("%1.pose[%2].%3").arg(p.interpolator).arg(p.index).arg(attr) : p.interpolator + "." + attr);
    if (args.isEmpty()) return;
    args.append(v);
    exec("setAttr", QJsonObject{{"args", args}});
}

void PoseEditor::show_settings() {
    const QList<Picked> all = picked();
    if (all.isEmpty()) {
        settings_->setCurrentIndex(0);
        return;
    }
    const bool pose = !all[0].pose.isEmpty();
    const QJsonObject row = row_of(all[0]);
    const bool was = loading_;
    loading_ = true;
    for (const auto& fill : pose ? pose_rows_ : interpolator_rows_) fill(row);
    loading_ = was;
    settings_->setCurrentIndex(pose ? 2 : 1);
}

void PoseEditor::rebuild() {
    QStringList chosen, closed;
    for (const Picked& p : picked()) chosen << p.interpolator + "|" + p.pose;
    for (int i = 0; i < tree_->topLevelItemCount(); ++i)
        if (!tree_->topLevelItem(i)->isExpanded()) closed << tree_->topLevelItem(i)->data(0, Interpolator).toString();
    tree_->clear();
    for (const QJsonValue& v : data_) {
        const QString path = v["path"].toString();
        auto* top = new QTreeWidgetItem(tree_, {v["name"].toString()});
        top->setData(0, Interpolator, path);
        top->setData(0, Index, -1);
        QFont bold = top->font(0);
        bold.setBold(true);
        top->setFont(0, bold);
        for (const QJsonValue& q : v["poses"].toArray()) {
            const QString pose = q["name"].toString();
            const int index = q["index"].toInt();
            auto* i = new QTreeWidgetItem(top, {pose});
            i->setData(0, Interpolator, path);
            i->setData(0, Pose, pose);
            i->setData(0, Index, index);
            const QString plug = QString("%1.pose[%2].").arg(path).arg(index);
            auto* type = new QComboBox(tree_);
            type->addItems(TYPES);
            connect(type, &QComboBox::activated, this, [plug](int k) { exec("setAttr", QJsonObject{{"args", QJsonArray{plug + "poseType", k}}}); });
            tree_->setItemWidget(i, Type, type);
            auto* on_box = new QCheckBox(tree_);
            connect(on_box, &QCheckBox::clicked, this, [plug](bool x) { exec("setAttr", QJsonObject{{"args", QJsonArray{plug + "isEnabled", x}}}); });
            tree_->setItemWidget(i, Enabled, on_box);
            const QJsonArray shapes = q["shapes"].toArray();
            if (!shapes.isEmpty()) {
                auto* edit = new QToolButton(tree_);
                edit->setText("Edit");
                edit->setCheckable(true);
                edit->setToolTip("Edits of the mesh go into this pose's shape until this is off. Go to the pose first.");
                connect(edit, &QToolButton::clicked, this, [shapes](bool x) {
                    for (const QJsonValue& s : shapes)
                        exec("sculptTarget", QJsonObject{{"args", QJsonArray{s["blendShape"]}}, {"edit", true}, {"target", x ? s["index"].toInt() : -1}});
                });
                tree_->setItemWidget(i, Edit, edit);
            }
            i->setSelected(chosen.contains(path + "|" + pose));
        }
        top->setExpanded(!closed.contains(path));
        top->setSelected(chosen.contains(path + "|"));
    }
}

void PoseEditor::update_values() {
    for (int k = 0; k < tree_->topLevelItemCount() && k < data_.size(); ++k) {
        QTreeWidgetItem* top = tree_->topLevelItem(k);
        const QJsonArray poses = data_.at(k)["poses"].toArray();
        for (int n = 0; n < top->childCount() && n < poses.size(); ++n) {
            QTreeWidgetItem* i = top->child(n);
            const QJsonObject q = poses[n].toObject();
            i->setData(Weight, Value, q["weight"].toDouble());
            if (auto* t = qobject_cast<QComboBox*>(tree_->itemWidget(i, Type))) t->setCurrentIndex(q["type"].toInt());
            if (auto* e = qobject_cast<QCheckBox*>(tree_->itemWidget(i, Enabled))) e->setChecked(q["enabled"].toVariant().toBool());
            if (auto* b = qobject_cast<QToolButton*>(tree_->itemWidget(i, Edit))) {
                bool editing = false;
                for (const QJsonValue& s : q["shapes"].toArray()) editing = editing || s["editing"].toBool();
                b->setChecked(editing);
            }
        }
    }
}

void PoseEditor::refresh() {
    data_ = ask("poseInterpolator", QJsonObject{{"query", true}, {"queried", QJsonArray{"listing"}}}).toArray();
    QStringList key;
    for (const QJsonValue& v : data_) {
        key << v["path"].toString() << v["name"].toString();
        for (const QJsonValue& q : v["poses"].toArray()) {
            key << QString::number(q["index"].toInt()) + q["name"].toString();
            for (const QJsonValue& s : q["shapes"].toArray()) key << s["blendShape"].toString() + QString::number(s["index"].toInt());
        }
        key << "|";
    }
    loading_ = true;
    const bool changed = key != layout_key_;
    if (changed) {
        layout_key_ = key;
        rebuild();
    }
    update_values();
    show_settings();
    loading_ = false;
    if (changed) remember_selection();
}

} // namespace az
