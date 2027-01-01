// The Rust host library's C interface. Strings are UTF-8; returned strings are freed with aztek_free.
#pragma once
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

void aztek_free(char* p);
void aztek_init(void);
// The address of the main window, for Python tools that parent Qt windows to it.
void aztek_set_main_window(void* window);
// The application's start-up: reads the saved preferences (up axis, new scene units, optionVars) and keeps them.
void aztek_use_prefs(void);
char* aztek_preferences_dir(void);
// Once the main window is up: loads the plug-ins marked to load at start and runs the user folder's userSetup scripts.
void aztek_startup_scripts(void);
// The application is about to quit: what listens for it hears.
void aztek_exiting(void);
char* aztek_mel(const char* src);
int aztek_python(const char* src);
char* aztek_exec(const char* name, const char* call_json);
char* aztek_exec_quiet(const char* name, const char* call_json);
// Finish with a null colour to cancel. Only the final colour is an edit.
void aztek_edit_color(const char* plug, const char* rgb_json, int finish);
uint64_t aztek_newest_undo_id(void);
void aztek_retract(void);
char* aztek_ask(const char* name, const char* call_json);
char* aztek_take_log(void);
void aztek_log(const char* text, int kind);
uint64_t aztek_version(void);
// Cheap selection change counters: equal pairs mean the selection list did not change, without listing it.
uint64_t aztek_object_selection_serial(void);
uint64_t aztek_component_selection_serial(void);
char* aztek_query(const char* what, const char* arg);
// The Script Editor's completion index: commands, MEL procedures and built-ins, and the Python modules. A class's
// members are loaded on first use: its module and name, as the module object carries it.
char* aztek_completion_index(void);
char* aztek_completion_class(const char* module, const char* name);
char* aztek_file(const char* op, const char* path);
void aztek_undo(void);
void aztek_redo(void);

// The feedback report. The link and text from {title, description, version, os, qt, attachments}: {url, title, body,
// fullBody, shortened}. A zipped copy of the scene, the scene untouched: {ok: bytes} or {error}.
char* aztek_feedback_issue(const char* call_json);
char* aztek_feedback_scene_zip(const char* path);

// Updates. The latest release on GitHub: {tag, name, body, url, assets: [{name, url, size, digest}]} or {error}.
// A download to a file, checked against the digest when given: null when it worked, else the reason. Both block.
char* aztek_update_latest(void);
char* aztek_update_download(const char* url, const char* path, const char* digest);
void aztek_update_progress(uint64_t* done, uint64_t* total);
void aztek_update_cancel(void);
// mGear built for this Aztek: the newest release with a zip for it, {tag, version, asset: {name, url, size, digest}}
// or {error}. Blocks.
char* aztek_mgear_release(void);
// A GET of a JSON document (the welcome screen's announcements): the body, or {error}. Blocks.
char* aztek_fetch_json(const char* url);

// Script UI: operations for the shell to mirror (null when none), what the user did, and the hook for what must answer
// at once. Dialogs run the event loop inside the hook, on top of a suspended command.
char* aztek_ui_take_ops(void);
void aztek_ui_event(const char* json);
typedef void (*AztekUiHook)(const char* kind, const char* json);
void aztek_ui_set_hook(AztekUiHook hook);
// The shelf bar's shelves, {"shelves": [names], "current": index}, for scripts to find as $gShelfTopLevel.
void aztek_ui_set_shelves(const char* json);
void aztek_ui_answer(const char* json);
void aztek_ui_progress_cancel(void);
int aztek_ui_in_hook(void);
void aztek_idle(void);

// An image file as RGBA, top row first; null when it can't be read. Given back with its size.
unsigned char* aztek_image_load(const char* path, int* width, int* height);
void aztek_image_free(unsigned char* data, int width, int height);

// Harold, the renderer: the render view's status JSON (an interactive render restarts here after an edit), an AOV or a
// kept snapshot (index >= 0) as RGBA after exposure and gamma (free with aztek_image_free), and batch rendering from
// the command line with no display (`aztek -render ...`), returning the exit code.
char* aztek_render_status(void);
// The report window's videos (#153): begin gives a handle (null if it can't), frame takes width x height RGBA rows
// stride bytes apart (0 on success), end writes the MP4 when keep is non-zero and returns its size, or -1.
void* aztek_video_begin(const char* path, int width, int height, int fps, int bits_per_second);
int aztek_video_frame(void* video, const unsigned char* rgba, int stride);
long long aztek_video_end(void* video, int keep);
unsigned char* aztek_render_image(const char* aov, int snapshot, double exposure, double gamma, int* width, int* height);
int aztek_render_batch(int argc, const char* const* argv);
int aztek_batch(int argc, const char* const* argv);
int aztek_python_main(int argc, const char* const* argv);

enum { AZTEK_XCB = 1, AZTEK_XLIB = 2, AZTEK_WIN32 = 3, AZTEK_WAYLAND = 4, AZTEK_APPKIT = 5 };

int aztek_view_create(int platform, void* display, uint64_t window, void* extra, int width, int height, double dpr,
                      const char* camera);
// Why views can't draw (Vulkan failed to start), or null.
char* aztek_view_error(void);
// 1 when views should draw with OpenGL: Vulkan failed to start, or AZTEK_VIEWPORT=opengl.
int aztek_view_wants_gl(void);
// An OpenGL view in the context current now, which must be current at every later call to it (#315).
typedef const void* (*aztek_gl_loader)(const char* name, void* user);
int aztek_view_create_gl(aztek_gl_loader loader, void* user, int width, int height, int samples, double dpr, const char* camera);
// The framebuffer an OpenGL view draws its next frame into, and its samples.
void aztek_view_gl_target(int id, unsigned int framebuffer, int samples);
void aztek_view_destroy(int id);
void aztek_view_resize(int id, int width, int height);
void aztek_view_render(int id);
void aztek_view_menu_overlay(int id, int x, int y, int width, const unsigned char* rgba, size_t len);
int aztek_view_mouse(int id, int kind, int button, double x, double y, int mods, int buttons);
int aztek_view_leave(int id);
// Whether a view drawn by Harold has more to show: 1 to draw it again, 0 not yet, -1 when another renderer draws it.
int aztek_view_harold(int id);
int aztek_view_on_cube(int id, double x, double y);
void aztek_view_wheel(int id, double delta);
void aztek_view_set(int id, const char* key, const char* value_json);
char* aztek_view_get(int id, const char* key);
int aztek_view_capture(int id, const char* path);
char* aztek_view_hit(int id, double x, double y);

#ifdef __cplusplus
}
#endif
