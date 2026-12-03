//! Small system commands: hardware, mouse, multiTouch, outputWindow, setMenuMode, setStartupMessage, dynPref,
//! binMembership, imfPlugins, mayaHasRenderSetup, whatsNewHighlight, menuSetPref and dynamicLoad. Each keeps its settings here for the session;
//! dynPref's are kept between sessions in optionVars, a node's bins in its binMembership attribute.

use std::sync::Mutex;

use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, FlagDef};
use aztek_scene::Session;
use serde_json::{json, Value};

fn f(n: &str, sh: &str, ty: ArgType, doc: &str) -> FlagDef {
    FlagDef::new(n, sh, ty, Value::Null, doc)
}

fn asked(a: &Args) -> Vec<String> {
    a.get("queried").and_then(Value::as_array).map(|v| v.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default()
}

fn truth(v: &Value) -> bool {
    v.as_bool().unwrap_or(v.as_f64().is_some_and(|x| x != 0.0) || v.as_str().is_some_and(|s| matches!(s, "true" | "on" | "yes" | "1")))
}

fn query_flags(c: CommandDef<Session>) -> CommandDef<Session> {
    c.flag(f("query", "q", ArgType::Bool, "Query mode."))
        .flag(f("edit", "e", ArgType::Bool, "Edit mode."))
        .flag(f("queried", "", ArgType::List, "Flags asked about in query mode."))
}

// ---------------------------------------------------------------------------------------------------------------------
// hardware

fn cpu_name() -> String {
    std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|t| t.lines().find(|l| l.starts_with("model name")).and_then(|l| l.split_once(':')).map(|(_, v)| v.trim().to_string()))
        .unwrap_or_else(|| std::env::consts::ARCH.to_string())
}

fn cpu_mhz() -> i64 {
    std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|t| t.lines().find(|l| l.starts_with("cpu MHz")).and_then(|l| l.split_once(':')).and_then(|(_, v)| v.trim().parse::<f64>().ok()))
        .map_or(0, |m| m.round() as i64)
}

fn processors() -> i64 {
    std::thread::available_parallelism().map_or(1, |n| n.get() as i64)
}

fn graphics() -> String {
    let r = crate::sys_info::opengl_renderer();
    if r.is_empty() { "unknown".to_string() } else { r }
}

fn hardware(_s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("cpuType") {
        return Ok(json!(cpu_name()));
    }
    if a.bool("megaHertz") {
        return Ok(json!(cpu_mhz()));
    }
    if a.bool("numProcessors") {
        return Ok(json!(processors()));
    }
    if a.bool("graphicsType") {
        return Ok(json!(graphics()));
    }
    if a.bool("brdType") {
        return Ok(json!(std::env::consts::ARCH));
    }
    Ok(json!([
        format!("Board type: {}", std::env::consts::ARCH),
        format!("CPU type: {}", cpu_name()),
        format!("Speed: {} MHz", cpu_mhz()),
        format!("Processors: {}", processors()),
        format!("Graphics: {}", graphics()),
    ]))
}

// ---------------------------------------------------------------------------------------------------------------------
// mouse, multiTouch and outputWindow: settings kept for the session.

struct Settings {
    scroll_wheel: bool,
    button_tracking: i64,
    gestures: bool,
    trackpad: i64,
    output_window: bool,
    startup_message: String,
}

static SETTINGS: Mutex<Settings> = Mutex::new(Settings {
    scroll_wheel: true,
    button_tracking: 1,
    gestures: true,
    trackpad: 1,
    output_window: false,
    startup_message: String::new(),
});

fn with<R>(f: impl FnOnce(&mut Settings) -> R) -> R {
    f(&mut SETTINGS.lock().unwrap_or_else(|e| e.into_inner()))
}

fn mouse(_s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("scrollWheelStatus") {
        return Ok(json!(with(|s| s.scroll_wheel as i64)));
    }
    if a.bool("mouseButtonTrackingStatus") {
        return Ok(json!(with(|s| s.button_tracking)));
    }
    if let Some(v) = a.get("enableScrollWheel").filter(|v| !v.is_null()) {
        let on = truth(v);
        with(|s| s.scroll_wheel = on);
        return Ok(json!(on as i64));
    }
    if let Some(v) = a.get("mouseButtonTracking").filter(|v| !v.is_null()) {
        let n = v.as_i64().unwrap_or(1);
        if n != 1 && n != 2 {
            fail!("mouse: -mouseButtonTracking takes 1 or 2.");
        }
        with(|s| s.button_tracking = n);
        return Ok(json!(n));
    }
    Ok(json!(0))
}

fn multi_touch(_s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("query") {
        return Ok(match asked(a).first().map(String::as_str) {
            Some("gestures") => json!(with(|s| s.gestures)),
            Some("trackpad") => json!(with(|s| s.trackpad)),
            Some(o) => fail!("multiTouch: -{o} can't be queried."),
            None => fail!("multiTouch: name the flag to query."),
        });
    }
    if let Some(v) = a.get("gestures").filter(|v| !v.is_null()) {
        let on = truth(v);
        with(|s| s.gestures = on);
    }
    if let Some(v) = a.get("trackpad").filter(|v| !v.is_null()) {
        let n = v.as_i64().unwrap_or(1);
        if n != 1 && n != 2 {
            fail!("multiTouch: -trackpad takes 1 (navigate as with a mouse) or 2 (the trackpad's own gestures).");
        }
        with(|s| s.trackpad = n);
    }
    Ok(Value::Null)
}

fn output_window(_s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("query") {
        return Ok(json!(with(|s| s.output_window)));
    }
    with(|s| s.output_window = true);
    Ok(Value::Null)
}

fn set_startup_message(_s: &mut Session, a: &Args) -> CmdResult {
    let text = a.pos_str(0).unwrap_or("").to_string();
    with(|s| s.startup_message = text);
    Ok(Value::Null)
}

/// The last message setStartupMessage was given.
pub fn startup_message() -> String {
    with(|s| s.startup_message.clone())
}

// ---------------------------------------------------------------------------------------------------------------------
// setMenuMode

fn set_menu_mode(s: &mut Session, a: &Args) -> CmdResult {
    if let Some(mode) = a.pos_str(0).filter(|m| !m.is_empty()) {
        s.run("menuSet", json!({"currentMenuSet": mode})).map_err(|e| aztek_ops::CommandError::new(format!("setMenuMode: {e}")))?;
    }
    s.run("menuSet", json!({"query": true, "queried": ["currentMenuSet"]}))
}

// ---------------------------------------------------------------------------------------------------------------------
// dynPref

/// dynPref's settings: (flag, short, optionVar, kind 0 bool 1 int, factory value).
const DYN_PREFS: &[(&str, &str, &str, u8, i64)] = &[
    ("autoCreate", "ac", "dynPrefAutoCreate", 0, 0),
    ("echoCollision", "ec", "dynPrefEchoCollision", 0, 0),
    ("runupFrom", "rf", "dynPrefRunupFrom", 1, 2),
    ("runupToCurrentTime", "rt", "dynPrefRunupToCurrentTime", 0, 1),
    ("saveOnQuit", "sq", "dynPrefSaveOnQuit", 0, 0),
    ("saveRuntimeState", "sr", "dynPrefSaveRuntimeState", 0, 1),
];

fn dyn_pref_value(s: &Session, var: &str, kind: u8, def: i64) -> Value {
    let v = s.option_vars.get(var).and_then(|v| v.as_i64().or_else(|| v.as_bool().map(i64::from))).unwrap_or(def);
    if kind == 0 { json!(v != 0) } else { json!(v) }
}

fn dyn_pref(s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("query") {
        let q = asked(a);
        let Some(name) = q.first() else { fail!("dynPref: name the setting to query") };
        let Some((_, _, var, kind, def)) = DYN_PREFS.iter().find(|p| p.0 == name) else { fail!("dynPref: -{name} can't be queried.") };
        return Ok(dyn_pref_value(s, var, *kind, *def));
    }
    for (n, _, var, kind, _) in DYN_PREFS {
        if let Some(v) = a.get(n).filter(|v| !v.is_null()) {
            let i = if *kind == 0 { truth(v) as i64 } else { v.as_i64().unwrap_or(0) };
            if *n == "runupFrom" && i != 1 && i != 2 {
                fail!("dynPref: -runupFrom takes 1 (the previous time) or 2 (the start time).");
            }
            s.option_vars.insert(var.to_string(), json!(i));
        }
    }
    Ok(Value::Null)
}

// ---------------------------------------------------------------------------------------------------------------------
// binMembership: a node's bins, kept in its binMembership attribute as names joined by ';'.

fn bins_of(s: &mut Session, node: &str) -> Vec<String> {
    s.run("getAttr", json!({"args": [format!("{node}.binMembership")]}))
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .map(|t| t.split(';').filter(|b| !b.is_empty()).map(str::to_string).collect())
        .unwrap_or_default()
}

fn set_bins(s: &mut Session, node: &str, bins: &[String]) -> Result<(), aztek_ops::CommandError> {
    s.run("setAttr", json!({"args": [format!("{node}.binMembership"), bins.join(";")], "type": "string"})).map(|_| ())
}

fn valid_bin_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(';') && !name.chars().any(char::is_whitespace)
}

fn bin_membership(s: &mut Session, a: &Args) -> CmdResult {
    let text = |k: &str| a.get(k).and_then(Value::as_str).map(str::to_string);
    if let Some(name) = text("isValidBinName") {
        return Ok(json!(valid_bin_name(&name)));
    }
    let mut nodes = a.named();
    if nodes.is_empty() {
        nodes = s.run("ls", json!({"selection": true})).map(|v| v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
    }
    if a.bool("listBins") {
        let mut out: Vec<String> = Vec::new();
        for n in &nodes {
            for b in bins_of(s, n) {
                if !out.contains(&b) {
                    out.push(b);
                }
            }
        }
        return Ok(json!(out));
    }
    if let Some(bin) = text("exists") {
        if nodes.is_empty() {
            fail!("binMembership: name the nodes.");
        }
        let all = nodes.iter().all(|n| bins_of(s, n).contains(&bin));
        return Ok(json!(all));
    }
    if nodes.is_empty() {
        fail!("binMembership: name or select the nodes.");
    }
    if let Some(bin) = text("addToBin") {
        if !valid_bin_name(&bin) {
            fail!("binMembership: '{bin}' isn't a valid bin name.");
        }
        for n in &nodes {
            let mut bins = bins_of(s, n);
            if !bins.contains(&bin) {
                bins.push(bin.clone());
                set_bins(s, n, &bins)?;
            }
        }
    }
    if let Some(bin) = text("removeFromBin") {
        for n in &nodes {
            let mut bins = bins_of(s, n);
            bins.retain(|b| *b != bin);
            set_bins(s, n, &bins)?;
        }
    }
    if let Some(bin) = text("makeExclusive") {
        if !valid_bin_name(&bin) {
            fail!("binMembership: '{bin}' isn't a valid bin name.");
        }
        for n in &nodes {
            set_bins(s, n, std::slice::from_ref(&bin))?;
        }
    }
    if let Some(from) = text("inheritBinsFromNodes") {
        let inherited = bins_of(s, &from);
        for n in &nodes {
            let mut bins = bins_of(s, n);
            for b in &inherited {
                if !bins.contains(b) {
                    bins.push(b.clone());
                }
            }
            set_bins(s, n, &bins)?;
        }
    }
    Ok(Value::Null)
}

// ---------------------------------------------------------------------------------------------------------------------
// imfPlugins: the image formats Aztek reads and writes, by keyword.

/// (plug-in name, keyword, extension, reads, writes, more than one frame in a file).
const IMAGE_FORMATS: &[(&str, &str, &str, bool, bool, bool)] = &[
    ("OpenEXR", "exr", "exr", true, true, false),
    ("PNG", "png", "png", true, true, false),
    ("Tiff", "tif", "tif", true, true, false),
    ("JPEG", "jpg", "jpg", true, true, false),
    ("Targa", "tga", "tga", true, true, false),
    ("BMP", "bmp", "bmp", true, false, false),
    ("HDR", "hdr", "hdr", true, false, false),
];

fn imf_plugins(_s: &mut Session, a: &Args) -> CmdResult {
    let q = asked(a);
    let Some(which) = a.pos_str(0).map(str::to_string) else {
        return Ok(json!(IMAGE_FORMATS.iter().map(|f| f.1).collect::<Vec<_>>()));
    };
    let Some(fmt) = IMAGE_FORMATS.iter().find(|f| f.1 == which || f.0.eq_ignore_ascii_case(&which) || f.2 == which) else {
        fail!("imfPlugins: no image format '{which}'.")
    };
    let want = q.first().cloned().or_else(|| ["extension", "keyword", "multiFrameSupport", "pluginName", "readSupport", "writeSupport"].iter().find(|k| a.bool(k)).map(|k| k.to_string()));
    Ok(match want.as_deref() {
        Some("extension") => json!(fmt.2),
        Some("keyword") => json!(fmt.1),
        Some("pluginName") => json!(fmt.0),
        Some("readSupport") => json!(fmt.3),
        Some("writeSupport") => json!(fmt.4),
        Some("multiFrameSupport") => json!(fmt.5),
        _ => json!(fmt.1),
    })
}

// ---------------------------------------------------------------------------------------------------------------------
// mayaHasRenderSetup and whatsNewHighlight

/// Aztek has no render setup: the answer is always no, and asking for it to be turned on only warns.
fn has_render_setup(_s: &mut Session, a: &Args) -> CmdResult {
    if !a.bool("query") && (a.has("enableCurrentSession") || a.has("enableDuringTests")) {
        crate::native_plugin::defer("// Warning: mayaHasRenderSetup: there is no render setup to turn on. //", crate::core::LineKind::Warning);
    }
    Ok(json!(false))
}

static HIGHLIGHT: Mutex<(bool, [f64; 3], bool)> = Mutex::new((false, [0.0, 0.73, 0.8], false));

fn whats_new_highlight(_s: &mut Session, a: &Args) -> CmdResult {
    let mut h = HIGHLIGHT.lock().unwrap_or_else(|e| e.into_inner());
    if a.bool("query") {
        return Ok(match asked(a).first().map(String::as_str) {
            Some("highlightOn") => json!(h.0),
            Some("highlightColor") => json!(h.1),
            Some("showStartupDialog") => json!(h.2),
            Some(o) => fail!("whatsNewHighlight: -{o} can't be queried."),
            None => fail!("whatsNewHighlight: name the flag to query."),
        });
    }
    if let Some(v) = a.get("highlightOn").filter(|v| !v.is_null()) {
        h.0 = truth(v);
    }
    if let Some(Value::Array(c)) = a.get("highlightColor") {
        for (i, x) in c.iter().take(3).enumerate() {
            h.1[i] = x.as_f64().unwrap_or(0.0).clamp(0.0, 1.0);
        }
    }
    if let Some(v) = a.get("showStartupDialog").filter(|v| !v.is_null()) {
        h.2 = truth(v);
    }
    Ok(Value::Null)
}

// ---------------------------------------------------------------------------------------------------------------------
// menuSetPref: the menu sets scripts made, kept between sessions in the user's preferences folder.

const MENU_SET_PREF_VERSION: i64 = 1;

fn menu_set_file(backup: bool) -> std::path::PathBuf {
    crate::user_folder::user_pref_dir().join(if backup { "menuSetPrefs.json.bak" } else { "menuSetPrefs.json" })
}

fn menu_set_query(s: &mut Session, set: &str, what: &str) -> Value {
    s.run("menuSet", json!({"args": [set], "query": true, "queried": [what]})).unwrap_or(Value::Null)
}

fn menu_sets_now(s: &mut Session) -> Value {
    let all = s.run("menuSet", json!({"query": true, "queried": ["allMenuSets"]})).unwrap_or(json!([]));
    let mut sets = Vec::new();
    for n in all.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>() {
        if menu_set_query(s, &n, "permanent").as_bool().unwrap_or(false) {
            continue;
        }
        sets.push(json!({
            "name": n,
            "label": menu_set_query(s, &n, "label"),
            "menus": menu_set_query(s, &n, "menuArray"),
            "hotBoxVisible": menu_set_query(s, &n, "hotBoxVisible"),
        }));
    }
    json!({"version": MENU_SET_PREF_VERSION, "sets": sets})
}

fn menu_set_pref(s: &mut Session, a: &Args) -> CmdResult {
    let file = menu_set_file(false);
    if a.bool("query") {
        return Ok(match asked(a).first().map(String::as_str) {
            Some("version") => {
                let saved: Value = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
                json!(saved.get("version").and_then(Value::as_i64).unwrap_or(MENU_SET_PREF_VERSION))
            }
            Some("exists") => json!(file.exists()),
            Some(o) => fail!("menuSetPref: -{o} can't be queried."),
            None => fail!("menuSetPref: name the flag to query."),
        });
    }
    if a.bool("exists") {
        return Ok(json!(file.exists()));
    }
    let write = |path: &std::path::Path, v: &Value| -> CmdResult<()> {
        if let Some(d) = path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        std::fs::write(path, serde_json::to_string_pretty(v).unwrap_or_default()).map_err(|e| aztek_ops::CommandError::new(format!("menuSetPref: can't write {}: {e}", path.display())))
    };
    if a.bool("removeAll") {
        let _ = std::fs::remove_file(&file);
    }
    if a.bool("saveBackup") {
        let v = menu_sets_now(s);
        write(&menu_set_file(true), &v)?;
    }
    if a.bool("saveAll") {
        let v = menu_sets_now(s);
        write(&file, &v)?;
    }
    if a.bool("loadAll") {
        let saved: Value = match std::fs::read_to_string(&file) {
            Ok(t) => serde_json::from_str(&t).map_err(|e| aztek_ops::CommandError::new(format!("menuSetPref: {} isn't readable: {e}", file.display())))?,
            Err(_) => return Ok(Value::Null),
        };
        for set in saved.get("sets").and_then(Value::as_array).into_iter().flatten() {
            let Some(name) = set.get("name").and_then(Value::as_str) else { continue };
            let label = set.get("label").and_then(Value::as_str).unwrap_or(name);
            let there = s.run("menuSet", json!({"exists": name})).ok().and_then(|v| v.as_bool()).unwrap_or(false);
            if there && !a.bool("force") {
                continue;
            }
            if !there {
                s.run("menuSet", json!({"args": [name], "label": label}))?;
            }
            let menus = set.get("menus").cloned().unwrap_or(json!([]));
            let hot = set.get("hotBoxVisible").and_then(Value::as_bool).unwrap_or(true);
            s.run("menuSet", json!({"args": [name], "edit": true, "label": label, "menuArray": menus, "hotBoxVisible": hot}))?;
        }
    }
    Ok(Value::Null)
}

// ---------------------------------------------------------------------------------------------------------------------
// dynamicLoad: shared libraries loaded into the program by path, kept loaded until unloaded.

static LIBRARIES: Mutex<Vec<(String, libloading::Library)>> = Mutex::new(Vec::new());

fn dynamic_load(_s: &mut Session, a: &Args) -> CmdResult {
    let mut libs = LIBRARIES.lock().unwrap_or_else(|e| e.into_inner());
    if a.bool("list") || (a.bool("query") && asked(a).iter().any(|q| q == "list")) {
        return Ok(json!(libs.iter().map(|l| l.0.clone()).collect::<Vec<_>>()));
    }
    let Some(path) = a.pos_str(0).map(str::to_string) else { fail!("dynamicLoad: name the library") };
    if a.bool("unload") {
        let before = libs.len();
        libs.retain(|l| l.0 != path);
        if libs.len() == before {
            fail!("dynamicLoad: {path} isn't loaded");
        }
        return Ok(json!(true));
    }
    if libs.iter().any(|l| l.0 == path) {
        return Ok(json!(true));
    }
    // SAFETY: loading a library runs its initialisers; the script asked for this library by path.
    let lib = unsafe { libloading::Library::new(&path) }.map_err(|e| aztek_ops::CommandError::new(format!("dynamicLoad: can't load {path}: {e}")))?;
    libs.push((path, lib));
    Ok(json!(true))
}

pub fn register(s: &mut Session) {
    let b = ArgType::Bool;
    s.register(
        CommandDef::new("hardware", "This machine's hardware: -cpuType, -megaHertz, -numProcessors, -graphicsType, -brdType. With none, a line for each.", hardware)
            .undoable(false)
            .flag(f("brdType", "brd", b, "The board's type."))
            .flag(f("cpuType", "cpu", b, "The processor's type."))
            .flag(f("graphicsType", "gfx", b, "The graphics device, once a view has been made."))
            .flag(f("megaHertz", "mhz", b, "The processor's speed in MHz."))
            .flag(f("numProcessors", "npr", b, "How many processors.")),
    );
    s.register(
        CommandDef::new("mouse", "The mouse's settings: -enableScrollWheel, -mouseButtonTracking 1 or 2, and their -scrollWheelStatus and -mouseButtonTrackingStatus.", mouse)
            .undoable(false)
            .flag(f("enableScrollWheel", "esw", b, "Use the scroll wheel (on)."))
            .flag(f("mouseButtonTracking", "mbt", ArgType::Int, "1 or 2: how the buttons are followed (1)."))
            .flag(f("mouseButtonTrackingStatus", "mbs", b, "The button tracking setting."))
            .flag(f("scrollWheelStatus", "sws", b, "Whether the scroll wheel is on: 1 or 0.")),
    );
    s.register(
        query_flags(CommandDef::new("multiTouch", "Touch devices: -gestures on or off, -trackpad 1 to navigate as with a mouse, 2 with the trackpad's own gestures.", multi_touch))
            .undoable(false)
            .flag(f("gestures", "g", b, "Use multi-touch gestures (on)."))
            .flag(f("trackpad", "t", ArgType::Int, "1 or 2 (1).")),
    );
    s.register(
        query_flags(CommandDef::new("outputWindow", "The output window, where the program's messages go: -show shows it; -q -show whether it has been.", output_window))
            .undoable(false)
            .flag(f("show", "sh", b, "Show it.")),
    );
    s.register(
        CommandDef::new("setStartupMessage", "The message the splash screen shows as the program starts.", set_startup_message)
            .undoable(false)
            .positional("message"),
    );
    s.register(
        CommandDef::new("setMenuMode", "Makes the menu set named current (menuSet -currentMenuSet), and gives back the current one.", set_menu_mode)
            .undoable(false)
            .positional("[menu set]"),
    );
    let mut dp = query_flags(CommandDef::new("dynPref", "Dynamics preferences, kept between sessions: -autoCreate, -echoCollision, -runupFrom 1 (the previous time) or 2 (the start time), -runupToCurrentTime, -saveOnQuit, -saveRuntimeState.", dyn_pref)).undoable(false);
    for (n, sh, _, kind, def) in DYN_PREFS {
        let ty = if *kind == 0 { b } else { ArgType::Int };
        dp = dp.flag(f(n, sh, ty, &format!("The {n} preference ({def} at first).")));
    }
    s.register(dp);
    let st = ArgType::String;
    s.register(
        query_flags(CommandDef::new("binMembership", "Which bins nodes are in, kept in each node's binMembership: -addToBin, -removeFromBin, -makeExclusive, -inheritBinsFromNodes; -exists and -listBins ask; -isValidBinName checks a name.", bin_membership))
            .positional("[nodes]")
            .flag(f("addToBin", "add", st, "Put the nodes in this bin."))
            .flag(f("removeFromBin", "rm", st, "Take the nodes out of this bin."))
            .flag(f("makeExclusive", "mke", st, "Put the nodes in this bin only."))
            .flag(f("inheritBinsFromNodes", "ibn", st, "Put the nodes in every bin this node is in."))
            .flag(f("exists", "ex", st, "Whether the nodes are all in this bin."))
            .flag(f("listBins", "lb", b, "The bins the nodes are in."))
            .flag(f("isValidBinName", "ivn", st, "Whether this would do as a bin's name."))
            .flag(f("notifyChanged", "nfc", b, "Tell editors the bins changed; they read them as they draw.")),
    );
    s.register(
        query_flags(CommandDef::new("imfPlugins", "The image formats there are, by keyword; with a keyword, -extension, -keyword, -pluginName, -readSupport, -writeSupport or -multiFrameSupport about it.", imf_plugins))
            .undoable(false)
            .positional("[keyword]")
            .flag(f("extension", "ext", b, "The file extension."))
            .flag(f("keyword", "key", b, "The keyword."))
            .flag(f("pluginName", "pn", b, "The format's name."))
            .flag(f("readSupport", "rs", b, "Whether it can be read."))
            .flag(f("writeSupport", "ws", b, "Whether it can be written."))
            .flag(f("multiFrameSupport", "mfs", b, "Whether a file can hold more than one frame.")),
    );
    s.register(
        query_flags(CommandDef::new("mayaHasRenderSetup", "Whether render setup is on: never here, as Aztek has no render setup.", has_render_setup))
            .undoable(false)
            .flag(f("enableCurrentSession", "ecs", b, "Ask for it this session: there is none, so a warning."))
            .flag(f("enableDuringTests", "edt", b, "Ask for it while testing: there is none, so a warning.")),
    );
    s.register(
        query_flags(CommandDef::new("whatsNewHighlight", "Highlighting of what is new in the menus: -highlightOn, -highlightColor, -showStartupDialog. Kept for the session.", whats_new_highlight))
            .undoable(false)
            .flag(f("highlightOn", "ho", b, "Highlight new items."))
            .flag(f("highlightColor", "hc", ArgType::Vec3, "The highlight's colour, 0 to 1."))
            .flag(f("showStartupDialog", "ssd", b, "Show the dialog listing them at start.")),
    );
    s.register(
        query_flags(CommandDef::new("menuSetPref", "The menu sets scripts made, kept between sessions: -saveAll, -saveBackup, -loadAll (-force replaces sets already there), -removeAll; -exists and -q -version ask about the saved file.", menu_set_pref))
            .undoable(false)
            .flag(f("saveAll", "sa", b, "Save them."))
            .flag(f("saveBackup", "sb", b, "Save a backup copy."))
            .flag(f("loadAll", "la", b, "Make the saved sets."))
            .flag(f("removeAll", "ra", b, "Forget the saved sets."))
            .flag(f("exists", "", b, "Whether sets are saved."))
            .flag(f("force", "f", b, "With -loadAll: sets already there take the saved menus."))
            .flag(f("version", "v", b, "The saved file's version.")),
    );
    s.register(
        query_flags(CommandDef::new("dynamicLoad", "Loads a shared library into the program by its path, and keeps it loaded; -unload lets it go, -list (or -q -list) lists those loaded.", dynamic_load))
            .undoable(false)
            .positional("library")
            .flag(f("list", "l", b, "The libraries loaded."))
            .flag(f("unload", "u", b, "Let the library go.")),
    );
}
