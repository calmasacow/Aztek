// Build with fileoptions.cpp, Qt6Widgets, -ffunction-sections and -Wl,--gc-sections.
#include "fileoptions.h"
#include "fbxui.h"
#include "usdui.h"
#include <QFile>
#include <QMessageBox>
#include <QTimer>
#include <QApplication>
#include <QFileDialog>
#include <QSettings>
#include <QTemporaryDir>

namespace az {
static QString project;
static QString rule;
QJsonValue ask(const QString& name, const QJsonObject& call) {
    if (name != "workspace") qFatal("Unexpected command");
    if (call.contains("fileRuleEntry")) return call.value("fileRuleEntry").toString() == "scenes" ? rule : QString();
    return project;
}

// These format panels are never requested for Alembic.
FbxPanel fbx_import_panel(QWidget*) { qFatal("Unexpected FBX import"); }
FbxPanel fbx_export_panel(QWidget*) { qFatal("Unexpected FBX export"); }
OptionsPanel usd_import_panel(QWidget*) { qFatal("Unexpected USD import"); }
OptionsPanel usd_export_panel(QWidget*) { qFatal("Unexpected USD export"); }
QWidget* main_window_widget() { return nullptr; }
}

static QFileDialog* browser() {
    az::browse_file(true, "Export", "scene.abc", "Alembic (*.abc)", {}, [](const QString&) {});
    for (auto* w : QApplication::topLevelWidgets())
        if (auto* d = qobject_cast<QFileDialog*>(w); d && d->isVisible()) return d;
    return nullptr;
}

int main(int argc, char** argv) {
    QApplication app(argc, argv);
    QTemporaryDir dir;
    if (!dir.isValid()) return 1;
    QSettings::setDefaultFormat(QSettings::IniFormat);
    QSettings::setPath(QSettings::IniFormat, QSettings::UserScope, dir.path());
    app.setOrganizationName("SaveFolderTest");
    auto* first = browser();
    if (!first) return 2;
    first->fileSelected(dir.filePath("first.abc"));
    first->close();
    auto* next = browser();
    if (!next || next->selectedFiles().value(0) != dir.filePath("scene.abc")) return 3;
    next->reject();
    const QString scene = QDir::current().filePath("shot.mb");
    if (az::save_dialog_start(scene) != dir.filePath("shot.mb")) return 4;
    const QString folder = dir.filePath(QString::fromUtf8("café's files"));
    if (!QDir().mkdir(folder)) return 6;
    if (!az::save_dialog_start({}).isEmpty() || az::save_dialog_start(folder) != folder) return 7;
    const QString existing = QDir(folder).filePath("existing.abc");
    if (!QFile(existing).open(QIODevice::WriteOnly)) return 8;
    auto* overwrite = browser();
    if (!overwrite) return 9;
    overwrite->selectFile(existing);
    bool refused = false;
    QTimer::singleShot(0, overwrite, [&] {
        if (auto* question = qobject_cast<QMessageBox*>(QApplication::activeModalWidget())) {
            refused = true;
            question->reject();
        }
    });
    static_cast<QDialog*>(overwrite)->accept();
    if (!refused || az::save_dialog_start(scene) != dir.filePath("shot.mb")) return 10;
    overwrite->reject();

    for (auto action : {az::FileAction::ExportAll, az::FileAction::ExportSelection}) {
        QString chosen;
        az::browse_file_with_options(true, action, "Export", "scene.abc", "Alembic (*.abc)", {},
                                     [&](const QString& file) { chosen = file; });
        QFileDialog* browser = nullptr;
        for (auto* w : QApplication::topLevelWidgets())
            if (w->isVisible() && (browser = w->findChild<QFileDialog*>())) break;
        if (!browser || browser->selectedFiles().value(0) != az::save_dialog_start("scene.abc")) return 11;
        browser->selectFile(QDir(folder).filePath("export"));
        static_cast<QDialog*>(browser)->accept();
        if (chosen != QDir(folder).filePath("export.abc") || az::save_dialog_start(scene) != QDir(folder).filePath("shot.mb")) return 12;
    }
    az::remember_save_folder(dir.filePath("missing/file.ma"));
    if (az::save_dialog_start(scene) != scene) return 5;

    az::project = QDir::currentPath();
    if (az::save_dialog_start(scene) != scene) return 18;
    az::remember_save_folder(dir.filePath("first.abc"));
    az::project = dir.filePath("project");
    if (!QDir().mkpath(dir.filePath("project/scenes"))) return 19;
    if (az::open_dialog_start() != dir.filePath("project/scenes")) return 20;
    az::rule = "shots";
    const QString shots = QDir(az::project).filePath("shots");
    if (!QDir().mkpath(shots)) return 13;
    if (az::save_dialog_start(scene) != QDir(shots).filePath("shot.mb")) return 14;
    az::remember_save_folder(QDir(folder).filePath("new.ma"));
    if (az::save_dialog_start(scene) != QDir(folder).filePath("shot.mb")) return 15;
    for (const QString& start : {QString(), folder}) {
        az::browse_file(false, "Import Alembic", start, "Alembic (*.abc)", {}, [](const QString&) {});
        QFileDialog* plain = nullptr;
        for (auto* w : QApplication::topLevelWidgets())
            if (w->isVisible() && (plain = qobject_cast<QFileDialog*>(w))) break;
        if (!plain || plain->directory().absolutePath() != (start.isEmpty() ? shots : folder)) return 21;
        plain->reject();
    }
    az::browse_file_with_options(false, az::FileAction::Import, "Import", {}, "Alembic (*.abc)", {}, [](const QString&) {});
    for (auto* w : QApplication::topLevelWidgets()) {
        if (!w->isVisible()) continue;
        if (auto* fd = w->findChild<QFileDialog*>()) return fd->directory().absolutePath() == shots ? 0 : 16;
    }
    return 17;
}
