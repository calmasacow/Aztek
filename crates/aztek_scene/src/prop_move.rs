//! propMove: a translate, rotate or scale that each object or component named receives in part. The n-th `-percent`
//! (or `-percentX`, `-percentY`, `-percentZ` for one axis) is the share the n-th item gets; an item past the last one
//! given gets all of it. Rotation and scale are about `-pivot` (the origin when not given), in world space.

use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, Commands, FlagDef};
use glam::{DMat3, DVec3};
use serde_json::{json, Value};

use crate::components;
use crate::session::Session;
use crate::transform::{euler_to_matrix, RotateOrder};

type Cmd = CommandDef<Session>;

/// The numbers of a multi-use flag, in the order given.
fn numbers(v: Option<&Value>) -> Vec<f64> {
    fn walk(v: &Value, out: &mut Vec<f64>) {
        match v {
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            Value::String(t) => out.extend(t.parse::<f64>().ok()),
            _ => out.extend(v.as_f64()),
        }
    }
    let mut out = Vec::new();
    if let Some(v) = v {
        walk(v, &mut out);
    }
    out
}

fn arr(v: DVec3) -> Value {
    json!([v.x, v.y, v.z])
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
}

fn prop_move(s: &mut Session, a: &Args) -> CmdResult {
    let translate = a.vec3("translate").map(DVec3::from_array);
    let rotate = a.vec3("rotate").map(DVec3::from_array);
    let scale = a.vec3("scale").map(DVec3::from_array);
    if translate.is_none() && rotate.is_none() && scale.is_none() {
        fail!("propMove: give -translate, -rotate or -scale");
    }
    let pivot = a.vec3("pivot").map(DVec3::from_array).unwrap_or(DVec3::ZERO);
    let mut items = a.named();
    if items.is_empty() {
        items = strings(&s.run("ls", json!({"selection": true, "flatten": true}))?);
    }
    if items.is_empty() {
        fail!("propMove: nothing named or selected");
    }
    let all = numbers(a.get("percent"));
    let axes = [numbers(a.get("percentX")), numbers(a.get("percentY")), numbers(a.get("percentZ"))];
    let share = |i: usize| {
        let whole = all.get(i).copied().unwrap_or(1.0);
        DVec3::new(axes[0].get(i).copied().unwrap_or(whole), axes[1].get(i).copied().unwrap_or(whole), axes[2].get(i).copied().unwrap_or(whole))
    };

    let before = strings(&s.run("ls", json!({"selection": true}))?);
    let mut result = Ok(());
    for (i, item) in items.iter().enumerate() {
        let p = share(i);
        let r = if components::is_component_string(item) { move_points(s, item, p, translate, rotate, scale, pivot) } else { move_object(s, item, p, translate, rotate, scale, pivot) };
        if let Err(e) = r {
            result = Err(e);
            break;
        }
    }
    let _ = if before.is_empty() { s.run("select", json!({"clear": true})) } else { s.run("select", json!({"args": before})) };
    result?;
    Ok(Value::Null)
}

fn turn(r: DVec3, p: DVec3) -> DMat3 {
    DMat3::from_mat4(euler_to_matrix(r * p, RotateOrder::Xyz))
}

fn move_points(s: &mut Session, item: &str, p: DVec3, t: Option<DVec3>, r: Option<DVec3>, sc: Option<DVec3>, pivot: DVec3) -> CmdResult<()> {
    s.run("select", json!({"args": [item]}))?;
    if let Some(sc) = sc {
        s.run("scaleComponents", json!({"by": arr(DVec3::ONE + (sc - DVec3::ONE) * p), "pivot": arr(pivot)}))?;
    }
    if let Some(r) = r {
        s.run("rotateComponents", json!({"by": arr(r * p), "pivot": arr(pivot)}))?;
    }
    if let Some(t) = t {
        s.run("moveComponents", json!({"by": arr(t * p)}))?;
    }
    Ok(())
}

fn move_object(s: &mut Session, item: &str, p: DVec3, t: Option<DVec3>, r: Option<DVec3>, sc: Option<DVec3>, pivot: DVec3) -> CmdResult<()> {
    let Some(id) = s.graph.find(item)? else { fail!("propMove: no object named {item}") };
    if let Some(sc) = sc {
        let f = DVec3::ONE + (sc - DVec3::ONE) * p;
        let at = crate::transform_ops::world_pivot(&mut s.graph, id);
        s.run("scale", json!({"args": [item], "by": arr(f)}))?;
        let to = pivot + f * (at - pivot);
        if to != at {
            s.run("move", json!({"args": [item], "by": arr(to - at), "space": "world"}))?;
        }
    }
    if let Some(r) = r {
        let at = crate::transform_ops::world_pivot(&mut s.graph, id);
        s.run("rotate", json!({"args": [item], "by": arr(r * p), "space": "world"}))?;
        let to = pivot + turn(r, p) * (at - pivot);
        if to != at {
            s.run("move", json!({"args": [item], "by": arr(to - at), "space": "world"}))?;
        }
    }
    if let Some(t) = t {
        s.run("move", json!({"args": [item], "by": arr(t * p), "space": "world"}))?;
    }
    Ok(())
}

pub fn register(c: &mut Commands<Session>) {
    let f = |name: &str, short: &str, ty: ArgType, doc: &str| FlagDef::new(name, short, ty, Value::Null, doc);
    c.register(
        Cmd::new(
            "propMove",
            "Translate, rotate or scale objects and components each by a share of the amount: the n-th -percent is the n-th \
             item's share (1 when not given), -percentX, -percentY and -percentZ that of one axis. Rotation and scale are \
             about -pivot, the origin by default, in world space.",
            prop_move,
        )
        .positional("objects")
        .flag(f("translate", "t", ArgType::Vec3, "The translation, in full."))
        .flag(f("rotate", "r", ArgType::Vec3, "The rotation, in full, about -pivot."))
        .flag(f("scale", "s", ArgType::Vec3, "The scale factors, in full, about -pivot."))
        .flag(f("pivot", "pi", ArgType::Vec3, "Where rotation and scale are about; the origin by default."))
        .flag(f("percent", "p", ArgType::Any, "The share of each item in turn, 1 for all of it. Repeatable.").multi(1))
        .flag(f("percentX", "px", ArgType::Any, "The share of each item in turn along X. Repeatable.").multi(1))
        .flag(f("percentY", "py", ArgType::Any, "The share along Y. Repeatable.").multi(1))
        .flag(f("percentZ", "pz", ArgType::Any, "The share along Z. Repeatable.").multi(1))
        .flag(f("worldSpace", "ws", ArgType::Bool, "In world space, which is how it always works.")),
    );
}
