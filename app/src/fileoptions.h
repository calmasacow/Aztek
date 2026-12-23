// The Import, Export All and Export Selection options windows, as the reference's: a File type, the options of that
// type, and the action, Apply and Close buttons. The action and Apply open the file browser on that type and do it.
#pragma once
#include <QJsonObject>
#include <QString>
#include <QWidget>
#include <functional>

namespace az {

QList<QPair<QString, QString>> standard_project_rules();
void restore_project(const QString& documents);
QString open_dialog_start();
QString save_dialog_start(const QString& suggestion);
void remember_save_folder(const QString& file);

enum class FileAction { Import, ExportAll, ExportSelection };

// The window. `run` imports or exports, through the file browser, as `type` (a File type name).
void file_options_window(QWidget* parent, FileAction action, std::function<void(const QString& type)> run);

// The File type the window was last left on, which the menu item without its option box goes by.
QString chosen_file_type(FileAction action);
// The file dialog filter for a File type, and its extension.
QString file_type_filter(const QString& type);
QString file_type_extension(const QString& type);
// Whether the export adds the type's extension to a name given without one.
bool default_file_extensions();

// A file browser that leaves the rest of Aztek usable while it is open and stays over the main window (#109): `done`
// gets the file chosen. save picks a name to write, else an existing file to read; start is a folder or a file name.
void browse_file(bool save, const QString& title, const QString& start, const QString& filters, const QString& selected,
                 std::function<void(const QString& file)> done);

// The same browser with the chosen type's options at its right, as the reference's Export and Import browsers have
// them (#122): the panel follows the file type filter, and its settings are kept when the file is taken.
void browse_file_with_options(bool save, FileAction action, const QString& title, const QString& start, const QString& filters,
                              const QString& selected, std::function<void(const QString& file)> done);

// A file imported by its type's saved import options, as File > Import reads it: also what a drop on the window does.
void import_file(const QString& f);

// glTF export settings, as the options panels keep them: the exportGltf flags they give.
QJsonObject gltf_export_flags();

} // namespace az
