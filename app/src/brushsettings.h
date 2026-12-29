// The Tool Settings pages of Sculpt Geometry, 3D Paint, Paint Hair Follicles and the Curve and Surface Editing tools.
#pragma once
#include <QString>
#include <QWidget>
#include <functional>

namespace az {

/// The tool's name as Tool Settings titles it; empty when the tool has no page here.
QString brush_title(const QString& tool);
/// Its page. `refresh` is set to what reads the settings again.
QWidget* brush_page(const QString& tool, QWidget* parent, std::function<void()>* refresh);

} // namespace az
