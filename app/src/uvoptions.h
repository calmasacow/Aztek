// The eight UV mapping options windows, as the reference lays them out: Automatic, Camera-based, Contour Stretch,
// Normal-based, Cylindrical, Planar, Spherical and Auto Seams.
#pragma once
#include <QJsonArray>
#include <QJsonObject>
#include <QPoint>
#include <QString>
#include <QVector>
#include <functional>

class QWidget;

namespace az {

// One UV mapping family: the runtime name used by shelves, menus and scripts, and the central command with the fixed
// flags that define the family. Every entry has a `<name>Options` runtime name that opens the window of `kind`.
struct UvMappingDef {
    const char* name;
    const char* label;
    const char* kind;
    const char* command;
    const char* fixed;
};

// The projection families, in one table.
const QVector<UvMappingDef>& uv_mapping_defs();
const UvMappingDef* uv_mapping_def(const QString& name);

// Runs the central command of a UV mapping runtime name with the option window's saved settings and the current
// construction-history state. `args` and `runner` are for callers such as the UV Editor that target canvas selections.
void uv_run_mapping_name(const QString& name, const QJsonArray& args = {},
                         std::function<void(const QString&, const QJsonObject&)> runner = {});

// One of the UV mapping option windows by kind: "auto", "camera", "contour", "normal", "cylindrical", "planar",
// "spherical" or "autoseam". Opens it non-modally; runner runs the chosen command, defaulting to exec + poke.
bool open_uv_mapping_options(QWidget* parent, const QString& kind, const QPoint& at = QPoint(),
                              std::function<void(const QString&, const QJsonObject&)> runner = {});

// Opens the window for a command's option box when it is one of the eight; false for any other command.
bool uv_open_mapping_options_for_command(QWidget* parent, const QString& command, const QString& title,
                                         const QJsonObject& fixed, const QPoint& at = QPoint());

// Opens the window for a UV mapping runtime command name or its `Options` name; false for any other name.
bool uv_open_mapping_options_for_name(QWidget* parent, const QString& name, const QPoint& at = QPoint());

// The call u3dLayout's Layout UVs Options window and its saved settings build, including padding unit conversion.
QJsonObject uv_layout_saved_call();

// Opens the Layout UVs Options window; runner runs u3dLayout with the chosen call, defaulting to exec + poke.
bool open_uv_layout_options(QWidget* parent, const QPoint& at = QPoint(),
                            std::function<void(const QString&, const QJsonObject&)> runner = {});

} // namespace az
