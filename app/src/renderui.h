// Harold from the interface: the Render and Harold menus of the Rendering menu set, the Render View, the Render Settings
// window, Render Sequence, and the Harold items of the Create menu.
#pragma once
#include <QString>

class QMenu;
class QWidget;

namespace az {

// renderview.cpp
void show_render_view(QWidget* parent);
QWidget* make_render_view(QWidget* parent);
// Render Current Frame: the Render View opens and the frame starts in the background.
void render_current_frame(QWidget* parent);
void render_ipr(QWidget* parent);
void redo_previous_render(QWidget* parent);
void render_sequence_dialog(QWidget* parent);
// Esc: stops the render under way, interactive or not, and any Render Sequence; false when nothing was running (#186).
bool abort_render();
QMenu* render_menu(QWidget* parent);
QMenu* harold_menu(QWidget* parent);
// Create > Harold: lights, the atmosphere and the standard surface.
void harold_create_menu(QMenu* create, QWidget* parent);
void create_harold_light(const QString& type);
void create_mesh_light();
void create_atmosphere();
// A sky made the render's background: the Background (Legacy) plug of the render settings.
void create_background();

// rendersettings.cpp
void show_render_settings(QWidget* parent);
// imagers.cpp: the imager stack, in Render Settings and the Render View.
QWidget* make_imager_stack(QWidget* parent);
// rendertotexture.cpp
void show_render_to_texture(QWidget* parent);

} // namespace az
