//! cameraView: camera bookmarks. A cameraView node keeps where a camera was, what it looked at and its up direction
//! (a 3D bookmark), or its 2D pan and zoom (a 2D one), and puts them back on a camera. Bookmarks of a camera are
//! connected to its bookmarks attribute.

use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, CommandError, FlagDef};
use aztek_scene::Session;
use serde_json::{json, Value};

fn f(n: &str, sh: &str, ty: ArgType, doc: &str) -> FlagDef {
    FlagDef::new(n, sh, ty, Value::Null, doc)
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
}

fn nums(v: &Value) -> Vec<f64> {
    fn walk(v: &Value, out: &mut Vec<f64>) {
        match v {
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            o => out.extend(o.as_f64().or_else(|| o.as_bool().map(|b| b as i64 as f64))),
        }
    }
    let mut out = Vec::new();
    walk(v, &mut out);
    out
}

fn get(s: &mut Session, plug: &str) -> Result<Vec<f64>, CommandError> {
    s.run("getAttr", json!({"args": [plug]})).map(|v| nums(&v))
}

/// A camera's transform and shape from either's name.
fn camera_of(s: &mut Session, name: &str) -> Result<(String, String), CommandError> {
    let ty = s.run("nodeType", json!({"args": [name]}))?;
    if ty.as_str() == Some("camera") {
        let parent = s.run("listRelatives", json!({"args": [name], "parent": true, "path": true})).map(|v| strings(&v))?;
        let Some(t) = parent.into_iter().next() else { return Err(CommandError::new(format!("cameraView: {name} has no transform"))) };
        return Ok((t, name.to_string()));
    }
    let shapes = s.run("listRelatives", json!({"args": [name], "shapes": true, "path": true, "type": "camera"})).map(|v| strings(&v))?;
    match shapes.into_iter().next() {
        Some(sh) => Ok((name.to_string(), sh)),
        None => Err(CommandError::new(format!("cameraView: {name} is not a camera"))),
    }
}

fn view_type(s: &mut Session, view: &str) -> i64 {
    get(s, &format!("{view}.viewType")).ok().and_then(|v| v.first().copied()).unwrap_or(0.0) as i64
}

fn set3(s: &mut Session, plug: &str, v: &[f64]) -> Result<(), CommandError> {
    s.run("setAttr", json!({"args": [plug, v[0], v[1], v[2]], "type": "double3"})).map(|_| ())
}

fn set1(s: &mut Session, plug: &str, v: f64) -> Result<(), CommandError> {
    s.run("setAttr", json!({"args": [plug, v]})).map(|_| ())
}

/// Keeps the camera's view (or its pan and zoom) in the bookmark.
fn store(s: &mut Session, view: &str, cam: &str) -> Result<(), CommandError> {
    let (tr, sh) = camera_of(s, cam)?;
    if view_type(s, view) == 1 {
        for at in ["horizontalPan", "verticalPan", "zoom"] {
            let v = get(s, &format!("{sh}.{at}"))?;
            set1(s, &format!("{view}.{at}"), v.first().copied().unwrap_or(0.0))?;
        }
        return Ok(());
    }
    let eye = nums(&s.run("camera", json!({"args": [tr.clone()], "query": true, "queried": ["position"]}))?);
    let coi = nums(&s.run("camera", json!({"args": [tr.clone()], "query": true, "queried": ["worldCenterOfInterest"]}))?);
    let m = nums(&s.run("xform", json!({"args": [tr.clone()], "query": true, "worldSpace": true, "matrix": true}))?);
    let up = if m.len() >= 16 { vec![m[4], m[5], m[6]] } else { vec![0.0, 1.0, 0.0] };
    if eye.len() < 3 || coi.len() < 3 {
        return Err(CommandError::new(format!("cameraView: can't read {cam}'s view")));
    }
    set3(s, &format!("{view}.eye"), &eye)?;
    set3(s, &format!("{view}.centerOfInterest"), &coi)?;
    set3(s, &format!("{view}.up"), &up)?;
    for at in ["focalLength", "orthographicWidth"] {
        let v = get(s, &format!("{sh}.{at}"))?;
        set1(s, &format!("{view}.{at}"), v.first().copied().unwrap_or(0.0))?;
    }
    let ortho = s.run("getAttr", json!({"args": [format!("{sh}.orthographic")]}))?;
    s.run("setAttr", json!({"args": [format!("{view}.orthographic"), ortho]}))?;
    Ok(())
}

/// Puts the bookmark back on the camera.
fn restore(s: &mut Session, view: &str, cam: &str) -> Result<(), CommandError> {
    let (tr, sh) = camera_of(s, cam)?;
    if view_type(s, view) == 1 {
        for at in ["horizontalPan", "verticalPan", "zoom"] {
            let v = get(s, &format!("{view}.{at}"))?;
            set1(s, &format!("{sh}.{at}"), v.first().copied().unwrap_or(0.0))?;
        }
        return Ok(());
    }
    let eye = get(s, &format!("{view}.eye"))?;
    let coi = get(s, &format!("{view}.centerOfInterest"))?;
    let up = get(s, &format!("{view}.up"))?;
    s.run("viewPlace", json!({"args": [tr.clone()], "eye": eye, "lookAt": coi, "up": up}))?;
    for at in ["focalLength", "orthographicWidth"] {
        let v = get(s, &format!("{view}.{at}"))?;
        set1(s, &format!("{sh}.{at}"), v.first().copied().unwrap_or(0.0))?;
    }
    let ortho = s.run("getAttr", json!({"args": [format!("{view}.orthographic")]}))?;
    s.run("setAttr", json!({"args": [format!("{sh}.orthographic"), ortho]}))?;
    let d = ((eye[0] - coi[0]).powi(2) + (eye[1] - coi[1]).powi(2) + (eye[2] - coi[2]).powi(2)).sqrt();
    if d > 1e-9 {
        set1(s, &format!("{sh}.centerOfInterest"), d)?;
    }
    Ok(())
}

fn bookmarks(s: &mut Session, sh: &str) -> Vec<String> {
    s.run("listConnections", json!({"args": [format!("{sh}.bookmarks")], "source": true, "destination": false})).map(|v| strings(&v)).unwrap_or_default()
}

fn add_bookmark(s: &mut Session, view: &str, cam: &str) -> Result<(), CommandError> {
    let (_, sh) = camera_of(s, cam)?;
    if bookmarks(s, &sh).iter().any(|b| b == view) {
        return Ok(());
    }
    s.run("connectAttr", json!({"args": [format!("{view}.message"), format!("{sh}.bookmarks")], "nextAvailable": true})).map(|_| ())
}

fn remove_bookmark(s: &mut Session, view: &str, cam: &str) -> Result<(), CommandError> {
    let (_, sh) = camera_of(s, cam)?;
    let plugs = s.run("listConnections", json!({"args": [format!("{view}.message")], "source": false, "destination": true, "plugs": true})).map(|v| strings(&v)).unwrap_or_default();
    for p in plugs {
        if p.starts_with(&format!("{}.bookmarks", sh.rsplit('|').next().unwrap_or(&sh))) || p.starts_with(&format!("{sh}.bookmarks")) {
            s.run("disconnectAttr", json!({"args": [format!("{view}.message"), p]}))?;
        }
    }
    Ok(())
}

/// The camera named, or the one the focused view looks through, or persp.
fn camera_arg(s: &mut Session, a: &Args) -> String {
    if let Some(c) = a.get("camera").and_then(Value::as_str).filter(|c| !c.is_empty()) {
        return c.to_string();
    }
    let panel = s.run("getPanel", json!({"withFocus": true})).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
    if !panel.is_empty() {
        if let Some(c) = s.run("modelPanel", json!({"args": [panel], "query": true, "queried": ["camera"]})).ok().and_then(|v| v.as_str().map(str::to_string)).filter(|c| !c.is_empty()) {
            return c;
        }
    }
    "persp".to_string()
}

fn camera_view(s: &mut Session, a: &Args) -> CmdResult {
    let names = a.named();
    if a.bool("query") {
        let Some(view) = names.first() else { fail!("cameraView: name the bookmark") };
        return Ok(json!(view_type(s, view)));
    }
    let cam = camera_arg(s, a);
    if a.bool("edit") {
        let Some(view) = names.first().cloned() else { fail!("cameraView: name the bookmark to edit") };
        if a.bool("setView") {
            store(s, &view, &cam)?;
        }
        if a.bool("setCamera") {
            restore(s, &view, &cam)?;
        }
        if a.bool("addBookmark") {
            add_bookmark(s, &view, &cam)?;
        }
        if a.bool("removeBookmark") {
            remove_bookmark(s, &view, &cam)?;
        }
        if let Some(t) = a.get("bookmarkType").and_then(Value::as_i64) {
            s.run("setAttr", json!({"args": [format!("{view}.viewType"), t.clamp(0, 1)]}))?;
        }
        return Ok(Value::Null);
    }
    camera_of(s, &cam)?;
    let name = a.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()).unwrap_or("cameraView1").to_string();
    let made = s.run("createNode", json!({"args": ["cameraView"], "name": name}))?;
    let view = made.as_str().unwrap_or("cameraView1").to_string();
    if let Some(t) = a.get("bookmarkType").and_then(Value::as_i64) {
        s.run("setAttr", json!({"args": [format!("{view}.viewType"), t.clamp(0, 1)]}))?;
    }
    store(s, &view, &cam)?;
    if a.bool("addBookmark") {
        add_bookmark(s, &view, &cam)?;
    }
    Ok(json!(view))
}

pub fn register(s: &mut Session) {
    let b = ArgType::Bool;
    s.register(
        CommandDef::new("cameraView", "Camera bookmarks: makes a cameraView keeping a camera's view (-bookmarkType 0) or its 2D pan and zoom (1); with -e, -setView keeps the camera's again, -setCamera puts it back on the camera, -addBookmark and -removeBookmark connect it to the camera's bookmarks. -animate is taken; the camera moves at once.", camera_view)
            .positional("[bookmark]")
            .flag(f("query", "q", b, "Query mode: the bookmark's type."))
            .flag(f("edit", "e", b, "Edit mode."))
            .flag(f("queried", "", ArgType::List, "Flags asked about in query mode."))
            .flag(f("camera", "c", ArgType::String, "The camera (the focused view's, or persp)."))
            .flag(f("name", "n", ArgType::String, "The new bookmark's name."))
            .flag(f("bookmarkType", "typ", ArgType::Int, "0 the view, 1 the 2D pan and zoom."))
            .flag(f("addBookmark", "ab", b, "Connect it to the camera's bookmarks."))
            .flag(f("removeBookmark", "rb", b, "Take it out of the camera's bookmarks."))
            .flag(f("setView", "sv", b, "Keep the camera's view in it."))
            .flag(f("setCamera", "sc", b, "Put it back on the camera."))
            .flag(f("animate", "an", b, "Move the camera there over time: taken, the camera moves at once.")),
    );
}
