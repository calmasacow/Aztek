//! Small system commands: hardware, mouse, multiTouch, outputWindow, setMenuMode, setStartupMessage and dynPref.
//! Each keeps its settings here for the session; dynPref's are kept between sessions in optionVars.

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
}
