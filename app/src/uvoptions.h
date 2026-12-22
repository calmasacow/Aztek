// The eight UV mapping option windows, as the reference lays them out: Automatic, Camera-based, Contour Stretch,
// Normal-based, Cylindrical, Planar, Spherical and Auto Seams.
#pragma once
#include <QJsonObject>
#include <QPoint>
#include <QString>
#include <functional>

class QWidget;

namespace az {

// One of the UV mapping option windows by kind: "auto", "camera", "contour", "normal", "cylindrical", "planar",
// "spherical" or "autoseam". Opens it non-modally; runner runs the chosen command, defaulting to exec + poke.
bool open_uv_mapping_options(QWidget* parent, const QString& kind, const QPoint& at = QPoint(),
                             std::function<void(const QString&, const QJsonObject&)> runner = {});

// Opens the window for a command's option box when it is one of the eight; false for any other command.
bool uv_open_mapping_options_for_command(QWidget* parent, const QString& command, const QString& title,
                                         const QJsonObject& fixed, const QPoint& at = QPoint());

} // namespace az
