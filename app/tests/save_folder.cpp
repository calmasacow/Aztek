// Build with fileoptions.cpp, Qt6Widgets, -ffunction-sections and -Wl,--gc-sections.
#include "fileoptions.h"
#include <QApplication>
#include <QFileDialog>
#include <QSettings>
#include <QTemporaryDir>

namespace az {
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
    az::remember_save_folder(dir.filePath("missing/file.ma"));
    if (az::save_dialog_start(scene) != scene) return 5;
}
