//! Small interface commands that hand work to what Aztek already has: launchImageEditor (the image viewer fcheck uses,
//! or the system's editor), editor (any editor by name), minimizeApp, showSelectionInTitle, renderThumbnailUpdate and swatchRefresh. The shell's
//! swatches redraw from their nodes whenever the scene changes, so the last two only check and keep their setting.

use std::cell::RefCell;
use std::path::Path;

use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, FlagDef};
use aztek_scene::Session;
use serde_json::{json, Value};

type Cmd = CommandDef<Session>;

fn f(n: &str, sh: &str, ty: ArgType, doc: &str) -> FlagDef {
    FlagDef::new(n, sh, ty, Value::Null, doc)
}

#[derive(Default)]
struct State {
    /// Windows whose title shows the selection: (window, its title without the selection).
    titled: Vec<(String, String)>,
    /// The selection as the titles last showed it.
    shown: Option<Vec<String>>,
    /// renderThumbnailUpdate: whether swatches and thumbnails follow changes.
    thumbnails_off: bool,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

fn window_exists(s: &mut Session, w: &str) -> bool {
    s.run("window", json!({"exists": true, "args": [w]})).ok().and_then(|v| v.as_bool()).unwrap_or(false)
}

fn selected_names(s: &Session) -> Vec<String> {
    s.graph.selection().iter().filter_map(|&id| s.graph.node(id).map(|n| n.name().to_string())).collect()
}

/// A window's title with the selection after its own: "Title: first" for one selected object, "Title: first ..." for
/// more than one, the title alone for none.
fn titled(base: &str, sel: &[String]) -> String {
    match sel {
        [] => base.to_string(),
        [one] => format!("{base}: {one}"),
        [first, ..] => format!("{base}: {first} ..."),
    }
}

/// Puts the selection into the titles of the windows that asked for it, when it changed since last time.
pub fn idle(s: &mut Session) {
    if with(|st| st.titled.is_empty()) {
        return;
    }
    let sel = selected_names(s);
    if with(|st| st.shown.as_ref() == Some(&sel)) {
        return;
    }
    let windows = with(|st| st.titled.clone());
    let mut kept = Vec::new();
    for (w, base) in windows {
        if !window_exists(s, &w) {
            continue;
        }
        let _ = s.run("window", json!({"edit": true, "title": titled(&base, &sel), "args": [w]}));
        kept.push((w, base));
    }
    with(|st| {
        st.titled = kept;
        st.shown = Some(sel);
    });
}

fn show_selection_in_title(s: &mut Session, a: &Args) -> CmdResult {
    let Some(w) = a.pos_str(0).map(str::to_string) else { fail!("showSelectionInTitle: name a window.") };
    if !window_exists(s, &w) {
        fail!("showSelectionInTitle: Object '{w}' not found.");
    }
    let base = s.run("window", json!({"query": true, "queried": ["title"], "args": [w]})).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_else(|| w.clone());
    with(|st| {
        st.titled.retain(|(n, _)| *n != w);
        st.titled.push((w, base));
        st.shown = None;
    });
    idle(s);
    Ok(Value::Null)
}

/// Where a file named on its own is looked for: as given, then the project's images folder.
fn image_file(s: &mut Session, name: &str) -> Option<String> {
    if Path::new(name).is_file() {
        return Some(name.to_string());
    }
    crate::sys_host::fcheck_files(s, name).0.into_iter().next().map(|p| p.to_string_lossy().into_owned())
}

fn launch_image_editor(s: &mut Session, a: &Args) -> CmdResult {
    if let Some(name) = a.get("viewImageFile").and_then(Value::as_str) {
        let Some(file) = image_file(s, name) else { fail!("launchImageEditor: {name} not found.") };
        s.run("fcheck", json!({"args": [file]}))?;
        return Ok(Value::Null);
    }
    if let Some(name) = a.get("editImageFile").and_then(Value::as_str) {
        let Some(file) = image_file(s, name) else { fail!("launchImageEditor: {name} not found.") };
        // The system's application for the file's type.
        crate::core::push_ui_request(format!("launch|{file}"));
        return Ok(Value::Null);
    }
    fail!("launchImageEditor: give -viewImageFile or -editImageFile.")
}

fn node_exists(s: &Session, n: &str) -> bool {
    s.graph.find(n).ok().flatten().is_some()
}

fn render_thumbnail_update(s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("query") {
        return Ok(json!(!with(|st| st.thumbnails_off)));
    }
    if let Some(n) = a.get("forceUpdate").and_then(Value::as_str) {
        if !node_exists(s, n) {
            fail!("renderThumbnailUpdate: Object '{n}' not found.");
        }
        return Ok(Value::Null);
    }
    if let Some(v) = a.positional.first() {
        let on = v.as_bool().unwrap_or_else(|| v.as_f64().is_some_and(|x| x != 0.0) || v.as_str().is_some_and(|t| matches!(t, "true" | "on" | "yes" | "1")));
        with(|st| st.thumbnails_off = !on);
    }
    Ok(Value::Null)
}

fn swatch_refresh(s: &mut Session, a: &Args) -> CmdResult {
    let names = a.named();
    let names = if names.is_empty() { selected_names(s) } else { names };
    for n in &names {
        if !node_exists(s, n) {
            fail!("swatchRefresh: Object '{n}' not found.");
        }
    }
    // The swatches redraw from the nodes as the shell polls the scene, so there is nothing more to do.
    Ok(json!(true))
}

/// editor: whatever editor is named, through its own command, as `control` does for controls.
fn any_editor(s: &mut Session, a: &Args) -> CmdResult {
    let name = a.pos_str(0).map(str::to_string);
    let kind = name.as_deref().and_then(crate::scriptui::control_kind_of).filter(|k| crate::scriptui::is_editor(k));
    if a.bool("exists") && !a.bool("query") && !a.bool("edit") {
        return Ok(json!(kind.is_some()));
    }
    let Some(n) = name else { fail!("editor: name an editor.") };
    let Some(kind) = kind else { fail!("editor: Object '{n}' not found.") };
    let mut call = Value::Object(a.flags.clone());
    call["args"] = Value::Array(a.positional.clone());
    s.run(&kind, call)
}

pub fn register(s: &mut Session) {
    let mut ed = Cmd::new("editor", "Edit and query any editor by name: -panel, -parent, -unParent, -filter, -mainListConnection and the rest of what editors share.", any_editor)
        .positional("editor")
        .undoable(false);
    ed = crate::scriptui::add_flags(
        ed,
        "control:ctl:b defineTemplate:dt:a docTag:dtg:a exists:ex:b filter:f:a forceMainConnection:fmc:a highlightConnection:hlc:a lockMainConnection:lck:b \
         mainListConnection:mlc:a panel:pnl:a parent:p:a selectionConnection:slc:a stateString:sts:b unParent:up:b unlockMainConnection:ulk:b \
         updateMainConnection:upd:b useTemplate:ut:a query:q:b edit:e:b queried::a",
    );
    s.register(ed);
    s.register(
        Cmd::new("showSelectionInTitle", "showSelectionInTitle window: the window's title shows the first selected object after its own, and follows the selection.", show_selection_in_title)
            .positional("window")
            .undoable(false),
    );
    s.register(
        Cmd::new("minimizeApp", "Minimizes the main window and the windows that go with it.", |_s, _a| {
            crate::core::push_ui_request("minimizeApp|".to_string());
            Ok(Value::Null)
        })
        .undoable(false),
    );
    s.register(
        Cmd::new("launchImageEditor", "-viewImageFile shows an image in the image viewer; -editImageFile opens it in the system's application for its type.", launch_image_editor)
            .flag(f("viewImageFile", "vif", ArgType::String, "An image to view."))
            .flag(f("editImageFile", "eif", ArgType::String, "An image to edit."))
            .undoable(false),
    );
    s.register(
        Cmd::new("renderThumbnailUpdate", "renderThumbnailUpdate on|off: whether shading swatches and thumbnails redraw as their nodes change; -q says which; -forceUpdate node redraws one now.", render_thumbnail_update)
            .positional("[on]")
            .flag(f("forceUpdate", "fu", ArgType::String, "A node whose swatch redraws now."))
            .flag(f("query", "q", ArgType::Bool, "Query mode."))
            .undoable(false),
    );
    s.register(
        Cmd::new("swatchRefresh", "swatchRefresh [nodes]: redraws the shading swatches of these nodes (the selection when none).", swatch_refresh)
            .positional("[nodes]")
            .undoable(false),
    );
}
