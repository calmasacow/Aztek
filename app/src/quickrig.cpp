// Skeleton > Quick Rig: a figure's meshes rigged in one go, or a step at a time. All of it is the aztekQuickRig command's
// work; the window shows what a character has and hands over the settings.
#include "editors.h"
#include "host.h"
#include <QCheckBox>
#include <QComboBox>
#include <QDoubleSpinBox>
#include <QFormLayout>
#include <QGroupBox>
#include <QHBoxLayout>
#include <QInputDialog>
#include <QJsonArray>
#include <QJsonObject>
#include <QLabel>
#include <QListWidget>
#include <QPushButton>
#include <QScrollArea>
#include <QSpinBox>
#include <QTabWidget>
#include <QVBoxLayout>

namespace az {

QWidget* quick_rig_window(QWidget* parent) {
    auto* win = new QWidget(parent, editor_window_flags());
    win->setWindowTitle("Quick Rig");
    win->setObjectName("quickRig");
    win->resize(420, 720);
    auto* root = new QVBoxLayout(win);
    auto* top = new QHBoxLayout();
    top->addWidget(new QLabel("Character", win));
    auto* who = new QComboBox(win);
    top->addWidget(who, 1);
    auto* fresh = new QPushButton("New", win);
    fresh->setToolTip("A new character.");
    auto* rename = new QPushButton("Rename...", win);
    top->addWidget(fresh);
    top->addWidget(rename);
    root->addLayout(top);
    auto* tabs = new QTabWidget(win);
    root->addWidget(tabs, 1);

    // Runs a step on the character picked.
    auto run = [who](QJsonObject call) {
        if (!who->currentText().isEmpty() && !call.contains("character")) call["character"] = who->currentText();
        exec("aztekQuickRig", call);
        Host::get()->poke();
    };

    auto* one = new QWidget(tabs);
    auto* ov = new QVBoxLayout(one);
    auto* text = new QLabel("Select the figure's meshes, standing up with the arms out or down, and rig them: a skeleton, a Humanoid IK character with a control rig, and the skin.", one);
    text->setWordWrap(true);
    ov->addWidget(text);
    auto* go = new QPushButton("Auto-Rig!", one);
    go->setMinimumHeight(36);
    ov->addWidget(go);
    ov->addStretch(1);
    tabs->addTab(one, "One-Click");
    QObject::connect(go, &QPushButton::clicked, win, [run] { run({{"auto", true}}); });

    auto* scroll = new QScrollArea(tabs);
    scroll->setWidgetResizable(true);
    scroll->setFrameShape(QFrame::NoFrame);
    auto* steps = new QWidget(scroll);
    auto* sv = new QVBoxLayout(steps);
    scroll->setWidget(steps);
    tabs->addTab(scroll, "Step-By-Step");
    auto group = [&](const char* title) {
        auto* b = new QGroupBox(title, steps);
        auto* v = new QVBoxLayout(b);
        sv->addWidget(b);
        return v;
    };
    auto button = [&](QBoxLayout* l, const char* label, const char* tip, std::function<void()> fn) {
        auto* b = new QPushButton(label, steps);
        b->setToolTip(tip);
        QObject::connect(b, &QPushButton::clicked, win, std::move(fn));
        l->addWidget(b);
        return b;
    };
    auto spin = [&](int lo, int hi, int v) {
        auto* s = new QSpinBox(steps);
        s->setRange(lo, hi);
        s->setValue(v);
        return s;
    };

    // 1: the meshes.
    auto* g1 = group("1. Geometry");
    auto* meshes = new QListWidget(steps);
    meshes->setMaximumHeight(90);
    meshes->setSelectionMode(QAbstractItemView::ExtendedSelection);
    g1->addWidget(meshes);
    auto* r1 = new QHBoxLayout();
    g1->addLayout(r1);
    button(r1, "Add Selected", "Adds the selected meshes.", [run] { run({{"addMeshes", true}}); });
    button(r1, "Remove", "Takes the meshes picked in the list off.", [run, meshes] {
        QJsonArray names;
        for (auto* i : meshes->selectedItems()) names.append(i->text());
        if (!names.isEmpty()) run({{"removeMeshes", true}, {"args", names}});
    });
    button(r1, "Clear", "Takes every mesh off.", [run] { run({{"clearMeshes", true}}); });
    QObject::connect(meshes, &QListWidget::itemDoubleClicked, win, [](QListWidgetItem* i) { exec("select", QJsonObject{{"args", QJsonArray{i->text()}}}); });

    // 2: the guides.
    auto* g2 = group("2. Guides");
    auto* f2 = new QFormLayout();
    g2->addLayout(f2);
    auto* method = new QComboBox(steps);
    method->addItem("Any Mesh", 3);
    method->addItem("Closed Mesh", 0);
    method->addItem("Closed Mesh with Parts Inside", 1);
    method->addItem("Mesh with Gaps", 2);
    method->addItem("No Embedding", 99);
    method->setToolTip("How the inside of the meshes is told from the outside. No Embedding uses average proportions.");
    f2->addRow("Embed Method", method);
    auto* res = new QComboBox(steps);
    res->addItems({"64", "128", "256", "512"});
    res->setCurrentText("256");
    f2->addRow("Resolution", res);
    auto* even = new QCheckBox("Symmetrical", steps);
    even->setChecked(true);
    f2->addRow(QString(), even);
    auto* spine = spin(1, 10, 3);
    f2->addRow("Spine Count", spine);
    auto* neck = spin(0, 10, 1);
    f2->addRow("Neck Count", neck);
    auto* clav = spin(0, 1, 1);
    f2->addRow("Shoulder Count", clav);
    auto* r2 = new QHBoxLayout();
    g2->addLayout(r2);
    button(r2, "Create/Update Guides", "Finds where the joints go and puts a locator at each.", [=] {
        run({{"guides", true}, {"segmentationMethod", method->currentData().toInt()}, {"segmentationResolution", res->currentText().toInt()}, {"symmetry", even->isChecked()},
             {"spineCount", spine->value()}, {"neckCount", neck->value()}, {"shoulderCount", clav->value()}});
    });
    auto* no_guides = button(r2, "Delete Guides", "Deletes the locators.", [run] { run({{"deleteGuides", true}}); });

    // 3: moving them.
    auto* g3 = group("3. User Adjustment of Guides");
    auto* guides = new QListWidget(steps);
    guides->setMaximumHeight(130);
    guides->setToolTip("Click a guide to select it, then move it in the view.");
    g3->addWidget(guides);
    QObject::connect(guides, &QListWidget::itemClicked, win, [](QListWidgetItem* i) { exec("select", QJsonObject{{"args", QJsonArray{i->data(Qt::UserRole).toString()}}}); });
    auto* r3 = new QHBoxLayout();
    g3->addLayout(r3);
    auto* lr = button(r3, "Mirror Left to Right", "Puts the right guides at the mirror of the left ones.", [run] { run({{"mirrorGuides", "left"}}); });
    auto* rl = button(r3, "Mirror Right to Left", "Puts the left guides at the mirror of the right ones.", [run] { run({{"mirrorGuides", "right"}}); });
    auto* show = new QCheckBox("Show Guides", steps);
    g3->addWidget(show);

    // 4: the skeleton.
    auto* g4 = group("4. Skeleton and Control Rig Generation");
    auto* stance = new QCheckBox("T-Stance Correction", steps);
    stance->setChecked(true);
    stance->setToolTip("The character's stance is a T whatever the arms do. The joints stay where the guides are.");
    g4->addWidget(stance);
    auto* rig = new QComboBox(steps);
    rig->addItems({"Skeleton and Control Rig", "Skeleton Only"});
    g4->addWidget(rig);
    auto* r4 = new QHBoxLayout();
    g4->addLayout(r4);
    auto* make = button(r4, "Create/Update Skeleton", "Makes the joints at the guides, in the character's slots. The skin goes with the skeleton it replaces.", [=] {
        run({{"skeleton", true}, {"tStance", stance->isChecked()}, {"controlRig", rig->currentIndex() == 0}});
    });
    auto* no_bones = button(r4, "Delete Skeleton", "Deletes the skeleton, its control rig and the skin.", [run] { run({{"deleteSkeleton", true}}); });

    // 5: the skin.
    auto* g5 = group("5. Skinning");
    auto* f5 = new QFormLayout();
    g5->addLayout(f5);
    auto* bind = new QComboBox(steps);
    bind->addItem("Geodesic Voxel", "voxel");
    bind->addItem("Closest Distance", "closest");
    f5->addRow("Binding Method", bind);
    auto* vox = new QComboBox(steps);
    vox->addItems({"64", "128", "256", "512", "1024"});
    vox->setCurrentText("256");
    f5->addRow("Resolution", vox);
    auto* fall = new QDoubleSpinBox(steps);
    fall->setRange(0.0, 1.0);
    fall->setSingleStep(0.05);
    fall->setValue(0.2);
    f5->addRow("Falloff", fall);
    auto* most = spin(1, 32, 3);
    f5->addRow("Max Influences", most);
    QObject::connect(bind, &QComboBox::currentIndexChanged, win, [vox, fall](int i) {
        vox->setEnabled(i == 0);
        fall->setEnabled(i == 0);
    });
    auto* r5 = new QHBoxLayout();
    g5->addLayout(r5);
    auto* skin = button(r5, "Create/Update Binding", "Skins the meshes to the skeleton.", [=] {
        run({{"bind", bind->currentData().toString()}, {"voxelResolution", vox->currentText().toInt()}, {"falloff", fall->value()}, {"maxInfluences", most->value()}});
    });
    auto* no_skin = button(r5, "Delete Binding", "Takes the skin off.", [run] { run({{"unbind", true}}); });
    sv->addStretch(1);

    auto refresh = [=] {
        const QJsonObject o = ask("aztekQuickRig", QJsonObject{{"query", true}}).toObject();
        QJsonObject me;
        QStringList names;
        for (const QJsonValue& v : o["characters"].toArray()) {
            names << v["name"].toString();
            if (v["name"] == o["current"]) me = v.toObject();
        }
        QSignalBlocker b1(who), b2(show);
        who->clear();
        who->addItems(names);
        who->setCurrentText(me["name"].toString());
        rename->setEnabled(!me.isEmpty());
        QStringList have;
        for (const QJsonValue& v : me["meshes"].toArray()) have << v.toString();
        QStringList shown;
        for (int i = 0; i < meshes->count(); ++i) shown << meshes->item(i)->text();
        if (have != shown) {
            meshes->clear();
            meshes->addItems(have);
        }
        QStringList slot_names, slots_shown;
        const QJsonArray all = me["guides"].toArray();
        for (const QJsonValue& v : all) slot_names << v["slot"].toString();
        for (int i = 0; i < guides->count(); ++i) slots_shown << guides->item(i)->text();
        if (slot_names != slots_shown) {
            guides->clear();
            guides->addItems(slot_names);
        }
        for (int i = 0; i < all.size(); ++i) guides->item(i)->setData(Qt::UserRole, all[i].toObject()["node"].toString());
        const QString holder = me["guideGroup"].toString();
        for (QWidget* w : {static_cast<QWidget*>(no_guides), static_cast<QWidget*>(lr), static_cast<QWidget*>(rl), static_cast<QWidget*>(show), static_cast<QWidget*>(make)}) w->setEnabled(!holder.isEmpty());
        show->setChecked(!holder.isEmpty() && ask("getAttr", QJsonObject{{"args", QJsonArray{holder + ".visibility"}}}).toVariant().toBool());
        show->setProperty("holder", holder);
        const bool bones = !me["skeleton"].toString().isEmpty();
        no_bones->setEnabled(bones);
        skin->setEnabled(bones && !have.isEmpty());
        no_skin->setEnabled(!me["skins"].toArray().isEmpty());
    };
    QObject::connect(show, &QCheckBox::toggled, win, [show](bool on) { exec("setAttr", QJsonObject{{"args", QJsonArray{show->property("holder").toString() + ".visibility", on}}}); });
    QObject::connect(who, &QComboBox::activated, win, [who, refresh] {
        exec("hikSetCurrentCharacter", QJsonObject{{"args", QJsonArray{who->currentText()}}});
        refresh();
    });
    QObject::connect(fresh, &QPushButton::clicked, win, [refresh] {
        exec("hikCreateDefinition");
        refresh();
    });
    QObject::connect(rename, &QPushButton::clicked, win, [win, who, refresh] {
        bool ok = false;
        const QString to = QInputDialog::getText(win, "Rename Character", "Name:", QLineEdit::Normal, who->currentText(), &ok).trimmed();
        if (!ok || to.isEmpty()) return;
        const QString made = exec("rename", QJsonObject{{"args", QJsonArray{who->currentText(), to}}}).toString();
        if (!made.isEmpty()) exec("hikSetCurrentCharacter", QJsonObject{{"args", QJsonArray{made}}});
        refresh();
    });
    refresh();
    QObject::connect(Host::get(), &Host::sceneChanged, win, [win, refresh] {
        if (win->isVisible()) refresh();
    });
    return win;
}

} // namespace az
