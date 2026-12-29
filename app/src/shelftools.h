// The windows behind the shelves' buttons: Type, SVG, the Motion Trail and Ghosting editors, the picture viewer, batch
// rendering and the Content Browser.
#pragma once
#include <QString>
#include <QStringList>

class QImage;
class QWidget;

namespace az {

// Editors by the ids make_editor_window takes: typeMesh, motionTrailEditor, ghostEditor, contentBrowser, baseMeshes. Null for another.
QWidget* make_shelf_window(const QString& id, QWidget* parent);

// Create > SVG: asks for a file and makes its shapes a mesh.
void create_svg_mesh(QWidget* parent);

// Pictures in a window that plays them: what Playblast and Show Batch Render open.
void show_pictures(const QString& title, const QStringList& files, double fps);

// Batch Render: the scene as it is, rendered by its render settings in a program of its own while Aztek stays usable.
void batch_render();
void cancel_batch_render();
void show_batch_render();

// Smart Extrude: the selected faces or edges extruded and the Move Tool taken up, to drag them out.
void smart_extrude();

} // namespace az
