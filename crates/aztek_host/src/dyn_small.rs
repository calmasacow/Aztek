//! Dynamics commands built on the scene's: runup (solve frame by frame up to a frame) and setDynamic (turn particle
//! objects' dynamics on or off).

use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, FlagDef};
use aztek_scene::Session;
use serde_json::{json, Value};

fn f(n: &str, sh: &str, ty: ArgType, doc: &str) -> FlagDef {
    FlagDef::new(n, sh, ty, Value::Null, doc)
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
}

fn number(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().and_then(|t| t.parse().ok()))
}

/// The earliest start frame of the scene's solvers, or the playback start with none.
fn start_frame(s: &mut Session) -> f64 {
    let solvers = s.run("ls", json!({"type": "solver"})).map(|v| strings(&v)).unwrap_or_default();
    let starts: Vec<f64> = solvers.iter().filter_map(|n| s.run("getAttr", json!({"args": [format!("{n}.startFrame")]})).ok().and_then(|v| number(&v))).collect();
    if let Some(m) = starts.into_iter().reduce(f64::min) {
        return m;
    }
    s.run("playbackOptions", json!({"query": true, "queried": ["minTime"]})).ok().and_then(|v| number(&v)).unwrap_or(1.0)
}

fn current(s: &mut Session) -> f64 {
    s.run("currentTime", json!({"query": true})).ok().and_then(|v| number(&v)).unwrap_or(1.0)
}

/// Solves each frame in turn up to -maxFrame (the current time when not given): from the solvers' start frame with
/// -fromStartFrame, otherwise from the frame after the current one. The time is left at the last frame. Solved frames
/// are kept in memory, so -cache asks for nothing more; -state can't be kept, there being no initial state to set.
fn runup(s: &mut Session, a: &Args) -> CmdResult {
    let now = current(s);
    let to = a.get("maxFrame").and_then(number).unwrap_or(now);
    let from = if a.bool("fromStartFrame") { start_frame(s) } else { now.min(to) };
    if a.bool("state") {
        crate::native_plugin::defer(
            "// Warning: runup: the state reached isn't kept as the initial state; there is no initial state to set. //",
            crate::core::LineKind::Warning,
        );
    }
    let mut frame = from;
    while frame <= to + 1e-9 {
        s.run("currentTime", json!({"args": [frame]}))?;
        frame += 1.0;
    }
    if (frame - 1.0 - to).abs() > 1e-9 {
        s.run("currentTime", json!({"args": [to]}))?;
    }
    Ok(json!(format!("Runup to frame {to} completed.")))
}

/// The particle shapes among the names given, or the selection: each one's shape when a transform is named.
fn particle_shapes(s: &mut Session, names: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for n in names {
        let shapes = s.run("listRelatives", json!({"args": [n], "shapes": true, "path": true})).map(|v| strings(&v)).unwrap_or_default();
        for c in std::iter::once(n.clone()).chain(shapes) {
            let is = s.run("ls", json!({"args": [c], "type": "particle"})).is_ok_and(|v| !strings(&v).is_empty());
            if is && !out.contains(&c) {
                out.push(c);
            }
        }
    }
    out
}

/// -on or -off sets isDynamic on the particle objects named or selected, or on all of them with -setAll; -setOn and
/// -setOff are the same as -on and -off. -allOnWhenRun and -disableAllOnWhenRun keep whether a batch run turns them
/// all on first. Gives back the objects changed.
fn set_dynamic(s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("allOnWhenRun") || a.bool("disableAllOnWhenRun") {
        let on = a.bool("allOnWhenRun");
        s.option_vars.insert("dynamicsAllOnWhenRun".into(), json!(on as i64));
        if !a.bool("on") && !a.bool("off") && !a.bool("setOn") && !a.bool("setOff") {
            return Ok(json!([]));
        }
    }
    let on = a.bool("on") || a.bool("setOn");
    let off = a.bool("off") || a.bool("setOff");
    if on == off {
        fail!("setDynamic: give -on or -off.");
    }
    let names = if a.bool("setAll") {
        s.run("ls", json!({"type": "particle"})).map(|v| strings(&v)).unwrap_or_default()
    } else {
        let given = a.named();
        if given.is_empty() { s.run("ls", json!({"selection": true})).map(|v| strings(&v)).unwrap_or_default() } else { given }
    };
    let shapes = particle_shapes(s, names);
    if shapes.is_empty() {
        fail!("setDynamic: no particle objects named or selected.");
    }
    for sh in &shapes {
        s.run("setAttr", json!({"args": [format!("{sh}.isDynamic"), on]}))?;
    }
    Ok(json!(shapes))
}

pub fn register(s: &mut Session) {
    let b = ArgType::Bool;
    s.register(
        CommandDef::new("runup", "Solve the dynamics frame by frame up to -maxFrame (the current time): from the start frame with -fromStartFrame, else from the current frame.", runup)
            .undoable(false)
            .flag(f("maxFrame", "mxf", ArgType::Float, "The frame to solve up to."))
            .flag(f("fromStartFrame", "fsf", b, "Start from the solvers' start frame."))
            .flag(f("fromPreviousFrame", "fpf", b, "Start from the frame last solved (the default)."))
            .flag(f("cache", "cch", b, "Keep the frames: solved frames are kept in memory anyway."))
            .flag(f("state", "st", b, "Keep the state reached as the initial state: there is no initial state here, so a warning.")),
    );
    s.register(
        CommandDef::new("setDynamic", "Turn particle objects' dynamics on or off (their isDynamic): those named or selected, or all with -setAll.", set_dynamic)
            .positional("[particle objects]")
            .flag(f("on", "", b, "Turn it on."))
            .flag(f("off", "", b, "Turn it off."))
            .flag(f("setOn", "", b, "As -on."))
            .flag(f("setOff", "", b, "As -off."))
            .flag(f("setAll", "all", b, "Every particle object in the scene."))
            .flag(f("allOnWhenRun", "awr", b, "A batch run turns them all on first."))
            .flag(f("disableAllOnWhenRun", "dwr", b, "A batch run leaves them as they are.")),
    );
}
