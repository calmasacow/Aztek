#include "colorprefs.h"
#include "host.h"

#include <QCheckBox>
#include <QComboBox>
#include <QFileDialog>
#include <QFormLayout>
#include <QHBoxLayout>
#include <QJsonArray>
#include <QJsonDocument>
#include <QLabel>
#include <QLineEdit>
#include <QPushButton>
#include <QSignalBlocker>

namespace az {

namespace {

// The config a new scene names, which is built in.
const char* const kDefaultConfig = "<AZTEK_RESOURCES>/OCIO-configs/Aztek-default/config.ocio";

QJsonValue setting(const char* flag) {
    return ask("colorManagementPrefs", QJsonObject{{"query", true}, {"queried", QJsonArray{flag}}});
}

void fill(QComboBox* c, const QJsonArray& names, const QString& now) {
    QSignalBlocker quiet(c);
    c->clear();
    for (const QJsonValue& n : names) c->addItem(n.toString());
    int i = c->findText(now);
    if (i < 0 && !now.isEmpty()) {
        c->addItem(now);
        i = c->count() - 1;
    }
    c->setCurrentIndex(i);
}

} // namespace

ColorManagementPage::ColorManagementPage(QWidget* parent) : QWidget(parent) {
    auto* f = new QFormLayout(this);
    f->setContentsMargins(0, 0, 0, 0);
    enable_ = new QCheckBox("Enable Color Management", this);
    enable_->setObjectName("cmEnable");
    enable_->setToolTip("For the whole of Aztek: the viewports, the Render View, textures and saved pictures");
    f->addRow("", enable_);

    auto* row = new QWidget(this);
    auto* h = new QHBoxLayout(row);
    h->setContentsMargins(0, 0, 0, 0);
    path_ = new QLineEdit(row);
    path_->setObjectName("cmConfigPath");
    browse_ = new QPushButton("Browse...", row);
    standard_ = new QPushButton("Default", row);
    standard_->setObjectName("cmConfigDefault");
    standard_->setToolTip("The path a new scene has");
    h->addWidget(path_, 1);
    h->addWidget(browse_);
    h->addWidget(standard_);
    f->addRow("OCIO Config Path:", row);
    in_use_ = new QLabel(this);
    in_use_->setObjectName("cmConfigInUse");
    in_use_->setWordWrap(true);
    f->addRow("", in_use_);

    space_ = new QComboBox(this);
    space_->setObjectName("cmRenderingSpace");
    space_->setToolTip("The colour space Harold renders in; textures are converted into it");
    display_ = new QComboBox(this);
    display_->setObjectName("cmDisplay");
    display_->setToolTip("The kind of screen colours are shown on");
    view_ = new QComboBox(this);
    view_->setObjectName("cmView");
    view_->setToolTip("How colours are shown on the display. The Render View's list shows the same choice; the viewports take the "
                      "one chosen here, and keep it when another is chosen in the Render View.");
    f->addRow("Rendering Space:", space_);
    f->addRow("Display:", display_);
    f->addRow("View:", view_);
    auto* note = new QLabel("These are the current scene's and are saved with it.", this);
    note->setWordWrap(true);
    f->addRow("", note);

    connect(enable_, &QCheckBox::clicked, this, [this](bool on) { change({{"cmEnabled", on}}); });
    auto use = [this](const QString& path) { change({{"cmConfigFileEnabled", true}, {"configFilePath", path}}); };
    connect(path_, &QLineEdit::editingFinished, this, [this, use] {
        if (path_->text().trimmed() != setting("configFilePath").toString()) use(path_->text().trimmed());
    });
    connect(standard_, &QPushButton::clicked, this, [use] { use(kDefaultConfig); });
    connect(browse_, &QPushButton::clicked, this, [this, use] {
        const QString p = QFileDialog::getOpenFileName(this, "OCIO Config", setting("configFileInUse").toString(), "OCIO config (*.ocio *.ocioz);;All Files (*)");
        if (!p.isEmpty()) use(p);
    });
    connect(space_, &QComboBox::textActivated, this, [this](const QString& n) { change({{"renderingSpaceName", n}}); });
    connect(display_, &QComboBox::textActivated, this, [this](const QString& n) { change({{"displayName", n}}); });
    connect(view_, &QComboBox::textActivated, this, [this](const QString& n) { change({{"viewName", n}}); });
    refresh();
    for (const char* k : {"cmEnabled", "cmConfigFileEnabled", "configFilePath", "renderingSpaceName"}) start_[k] = setting(k);
    start_["viewTransformName"] = QString("%1 (%2)").arg(setting("viewName").toString(), setting("displayName").toString());
}

void ColorManagementPage::change(const QJsonObject& flags) {
    touched_ = true;
    QJsonObject call = flags;
    call["edit"] = true;
    exec("colorManagementPrefs", call);
    key_.clear();
    refresh();
}

void ColorManagementPage::revert() {
    if (touched_) change(start_);
    touched_ = false;
}

void ColorManagementPage::refresh() {
    QJsonObject now;
    for (const char* k : {"cmEnabled", "configFilePath", "configFileInUse", "renderingSpaceName", "renderingSpaceNames", "displayName", "displayNames", "viewName", "viewNames"})
        now[k] = setting(k);
    const QString key = QString::fromUtf8(QJsonDocument(now).toJson(QJsonDocument::Compact));
    if (key == key_) return;
    key_ = key;
    const bool on = now["cmEnabled"].toBool();
    enable_->setChecked(on);
    // Not under someone typing.
    if (!path_->hasFocus() || !path_->isModified()) {
        path_->setText(now["configFilePath"].toString());
        path_->setCursorPosition(0);
        path_->setToolTip(path_->text());
    }
    const QString file = now["configFileInUse"].toString();
    const bool own = file.isEmpty() || file.startsWith("<AZTEK_RESOURCES>");
    const bool missing = file.isEmpty() && now["configFilePath"].toString() != kDefaultConfig;
    in_use_->setText(!own ? "In use: " + file
                          : missing ? QString("In use: Aztek's default config, as there is no file that can be read at this path.")
                                    : QString("In use: Aztek's own config."));
    fill(space_, now["renderingSpaceNames"].toArray(), now["renderingSpaceName"].toString());
    fill(display_, now["displayNames"].toArray(), now["displayName"].toString());
    fill(view_, now["viewNames"].toArray(), now["viewName"].toString());
    for (QWidget* w : QList<QWidget*>{path_, browse_, standard_, in_use_, space_, display_, view_}) w->setEnabled(on);
}

} // namespace az
