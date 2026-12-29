//! MEL's own functions and the standard script procedures scripts rely on: strings, math, arrays, environment, eval.

use std::path::{Path, PathBuf};

use super::interp::{err, Flow, Interp, R};
use super::pattern::{glob, regex_find};
use super::value::{Ty, Value};
use crate::core::LineKind;

/// Every name `call` answers.
pub const NAMES: &[&str] = &[
    "getApplicationVersionAsFloat", "getProcArguments", "print", "eval", "evalEcho", "evalDeferred", "source", "loadPluginLanguageResources", "error", "warning", "python", "whatIs", "exists", "env", "getenv", "putenv", "size", "sizeBytes",
    "substring", "tokenize", "tokenizeList", "match", "gmatch", "substitute", "substituteAllString", "strip", "toupper", "tolower", "startsWith", "endsWith", "strcmp", "stringArrayToString",
    "stringToStringArray", "stringArrayContains", "stringArrayRemove", "stringArrayRemoveExact", "stringArrayRemoveDuplicates", "stringArrayCount", "stringArrayFind", "stringArrayCatenate",
    "stringArrayInsertAtIndex", "stringArrayReverse", "startString", "endString", "capitalizeString", "shortNameOf", "rootOf", "longNameOf", "basename", "dirname", "fromNativePath",
    "toNativePath", "encodeString", "isValidString", "isValidObjectName", "formValidObjectName", "abs", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sind", "cosd", "tand", "asind",
    "acosd", "atand", "atan2d", "sinh", "cosh", "tanh", "sqrt", "pow", "exp", "log", "log10", "floor", "ceil", "round", "trunc", "fmod", "min", "max", "clamp", "sign", "rand", "seed",
    "deg_to_rad", "rad_to_deg", "hypot", "mag", "cross", "dot", "unit", "angle", "linstep", "smoothstep", "sort", "clear", "appendStringArray", "intArrayFind", "floatArrayFind",
    "intArrayContains", "floatArrayContains", "intArrayCount", "floatArrayCount", "intArrayRemove", "floatArrayRemove", "intArrayRemoveDuplicates", "floatArrayRemoveDuplicates",
    "intArrayInsertAtIndex", "floatArrayInsertAtIndex", "intArrayToString", "floatArrayToString", "catch", "catchQuiet",
    // The reference's Language: Math and Strings additions (step 7).
    "constrainValue", "crossProduct", "dotProduct", "equivalent", "equivalentTol", "floatEq", "erf", "erfc", "gamma", "besselj0", "besselj1", "besseljn",
    "bessely0", "bessely1", "besselyn", "hsv_to_rgb", "rgb_to_hsv", "maxfloat", "minfloat", "maxint", "minint", "normalize", "pointMatrixMult", "randstate",
    "delrandstr", "containsMultibyte", "copyArray", "interToUI", "nodeAttrJoin", "stringArrayAddPrefix", "stringArrayRemovePrefix",
    "stringArrayDuplicates", "stringArrayIntersection", "floatArrayRemoveAtIndex", "intArrayRemoveAtIndex",
    "SmoothBindSkin", "SmoothBindSkinOptions", "aztekApplyBindSkin", "aztekWrapBoundSkins",
];

/// melOptions -duplicateVariableWarnings: as a script is sourced, a warning for each variable declared twice in one scope.
fn dup_warnings(it: &mut Interp, text: &str, file: &str) {
    let on = it.core.s.option_vars.get(crate::sys_info::DUP_WARNINGS_VAR).is_some_and(|v| v.as_i64().unwrap_or(0) != 0 || v.as_bool() == Some(true));
    if !on {
        return;
    }
    for name in super::dupvars::duplicates(text) {
        it.core.push(format!("// Warning: {file}: variable \"${name}\" is declared again in the same scope. //"), LineKind::Warning);
    }
}

/// The linear tolerance `equivalent` compares by: the reference's default (its page's example, `tolerance -q -l`).
const LINEAR_TOLERANCE: f64 = 0.001;

/// HSV (each 0 to 1) to RGB.
fn hsv_rgb(h: f64, s: f64, v: f64) -> [f64; 3] {
    if s <= 0.0 {
        return [v, v, v];
    }
    let h = (h.rem_euclid(1.0)) * 6.0;
    let i = h.floor();
    let f = h - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match i as i32 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

fn rgb_hsv(c: [f64; 3]) -> [f64; 3] {
    let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    let d = hi - lo;
    let s = if hi > 0.0 { d / hi } else { 0.0 };
    if d <= 0.0 {
        return [0.0, s, hi];
    }
    let h = if hi == c[0] {
        (c[1] - c[2]) / d
    } else if hi == c[1] {
        2.0 + (c[2] - c[0]) / d
    } else {
        4.0 + (c[0] - c[1]) / d
    };
    [(h / 6.0).rem_euclid(1.0), s, hi]
}

/// interToUI: "graphEditor" to "Graph Editor": a space before each capital that follows a lower case letter, the first
/// letter capitalised.
fn inter_to_ui(t: &str) -> String {
    let mut out = String::new();
    let mut prev: Option<char> = None;
    for c in t.chars() {
        if c.is_uppercase() && prev.is_some_and(|p| p.is_lowercase() || p.is_ascii_digit()) {
            out.push(' ');
        }
        if prev.is_none() {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
        prev = Some(c);
    }
    out
}

fn three(v: &Value) -> [f64; 3] {
    let e: Vec<f64> = v.elements().iter().map(Value::to_float).collect();
    [e.first().copied().unwrap_or(0.0), e.get(1).copied().unwrap_or(0.0), e.get(2).copied().unwrap_or(0.0)]
}

fn unit3(v: [f64; 3]) -> [f64; 3] {
    let m = v_mag(v);
    if m == 0.0 {
        v
    } else {
        [v[0] / m, v[1] / m, v[2] / m]
    }
}

fn wrong(name: &str) -> Flow {
    Flow::Error(format!("Wrong number of arguments on call to {name}."))
}

fn s(v: &Value) -> String {
    v.to_text()
}

fn strs(v: &Value) -> Vec<String> {
    v.elements().iter().map(Value::to_text).collect()
}

fn vs(a: Vec<String>) -> Value {
    Value::StrArr(a)
}

fn chars_between(t: &str, a: usize, b: usize) -> String {
    t.chars().skip(a).take(b.saturating_sub(a)).collect()
}

fn tokenize(text: &str, seps: Option<&str>) -> Vec<String> {
    let is_sep = |c: char| match seps {
        Some(set) => set.contains(c),
        None => c.is_whitespace(),
    };
    text.split(is_sep).filter(|t| !t.is_empty()).map(str::to_string).collect()
}

/// Directories scripts are looked for in.
fn script_dirs() -> Vec<PathBuf> {
    let mut out = vec![PathBuf::from(".")];
    for var in ["AZTEK_SCRIPT_PATH", "MAYA_SCRIPT_PATH"] {
        if let Some(v) = std::env::var_os(var) {
            out.extend(std::env::split_paths(&v));
        }
    }
    out
}

/// `name.mel` on the script path. The name may already carry the extension, as `whatIs` is often
/// given `script.mel`; only plain names: anything else isn't a script file on the path.
pub fn find_script(name: &str) -> Option<PathBuf> {
    let stem = name.strip_suffix(".mel").unwrap_or(name);
    if stem.is_empty() || !stem.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    script_dirs().into_iter().map(|d| d.join(format!("{stem}.mel"))).find(|p| p.is_file())
}

fn resolve_source(file: &str) -> Option<PathBuf> {
    let direct = Path::new(file);
    let named = if direct.extension().is_some() { file.to_string() } else { format!("{file}.mel") };
    if direct.is_absolute() {
        return [direct.to_path_buf(), PathBuf::from(&named)].into_iter().find(|p| p.is_file());
    }
    for d in script_dirs() {
        for candidate in [d.join(file), d.join(&named)] {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn step(a: f64, b: f64, x: f64) -> f64 {
    if a == b {
        return if x < a { 0.0 } else { 1.0 };
    }
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

fn int_like(a: &Value, b: &Value) -> bool {
    matches!((a, b), (Value::Int(_), Value::Int(_)))
}

fn v_mag(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn v_dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Next value in 0..1 from the seeded generator.
fn next_rand(it: &mut Interp) -> f64 {
    let st = &mut it.core.mel_state;
    let mut x = st.rng;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    st.rng = x;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => x == y,
        _ => a.to_float() == b.to_float(),
    }
}

/// A builtin by name; None when there is none of that name.
pub fn call(it: &mut Interp, name: &str, a: &mut Vec<Value>) -> Option<R<Value>> {
    if super::builtins_sys::NAMES.contains(&name) {
        return Some(super::builtins_sys::run(it, name, a));
    }
    if !NAMES.contains(&name) {
        return None;
    }
    Some(run(it, name, a))
}

fn run(it: &mut Interp, name: &str, a: &mut Vec<Value>) -> R<Value> {
    let n = a.len();
    let need = |want: usize| -> R<()> {
        if n == want {
            Ok(())
        } else {
            Err(wrong(name))
        }
    };
    // One float in, one float out.
    let unary: Option<fn(f64) -> f64> = match name {
        "sin" => Some(f64::sin),
        "cos" => Some(f64::cos),
        "tan" => Some(f64::tan),
        "asin" => Some(f64::asin),
        "acos" => Some(f64::acos),
        "atan" => Some(f64::atan),
        "sind" => Some(|x| x.to_radians().sin()),
        "cosd" => Some(|x| x.to_radians().cos()),
        "tand" => Some(|x| x.to_radians().tan()),
        "asind" => Some(|x| x.asin().to_degrees()),
        "acosd" => Some(|x| x.acos().to_degrees()),
        "atand" => Some(|x| x.atan().to_degrees()),
        "sinh" => Some(f64::sinh),
        "cosh" => Some(f64::cosh),
        "tanh" => Some(f64::tanh),
        "sqrt" => Some(f64::sqrt),
        "exp" => Some(f64::exp),
        "log" => Some(f64::ln),
        "log10" => Some(f64::log10),
        "floor" => Some(f64::floor),
        "ceil" => Some(f64::ceil),
        "round" => Some(f64::round),
        "trunc" => Some(f64::trunc),
        "deg_to_rad" => Some(f64::to_radians),
        "rad_to_deg" => Some(f64::to_degrees),
        _ => None,
    };
    if let Some(f) = unary {
        need(1)?;
        if a[0].is_array() || matches!(a[0], Value::Void) {
            return err(format!("Wrong type of argument on call to {name}."));
        }
        return Ok(Value::Float(f(a[0].to_float())));
    }
    match name {
        "getProcArguments" => {
            need(1)?;
            let w = s(&a[0]);
            match it.proc_params(&w) {
                Some(list) => Ok(Value::StrArr(list)),
                None => err(format!("Cannot find procedure \"{w}\".")),
            }
        }
        "print" => {
            for v in a.iter() {
                match v {
                    Value::Str(t) => it.write_print(t),
                    Value::Void => {}
                    Value::Int(_) | Value::Float(_) => it.write_print(&v.to_text()),
                    // Vectors, matrices and each array element get a line.
                    Value::Vector(_) | Value::Matrix(..) => it.write_print(&format!("{}\n", v.to_text())),
                    arr => {
                        for e in arr.elements() {
                            it.write_print(&format!("{}\n", e.to_text()));
                        }
                    }
                }
            }
            Ok(Value::Void)
        }
        "eval" | "evalEcho" => {
            let src = a.iter().map(s).collect::<Vec<_>>().join(" ");
            if name == "evalEcho" {
                it.flush_print();
                it.core.push(src.clone(), LineKind::Echo);
            }
            it.run_quiet(&src, None)
        }
        "SmoothBindSkin" => it.run_quiet("performBindSkin 0;", None),
        "SmoothBindSkinOptions" => it.run_quiet("performBindSkin 1;", None),
        "aztekApplyBindSkin" => it.apply_bind_skin(),
        "aztekWrapBoundSkins" => {
            need(1)?;
            let skins: Vec<_> = a[0].elements().iter().map(s).collect();
            match aztek_scene::deform_extra::wrap_bound_skins(&mut it.core.s.graph, &skins) {
                Ok(nodes) => Ok(Value::StrArr(nodes)),
                Err(e) => err(e.to_string()),
            }
        }
        "evalDeferred" => {
            let src = a.iter().filter(|v| !matches!(v, Value::Str(t) if t.starts_with('-') && t.len() > 1 && !t.contains(' '))).map(s).collect::<Vec<_>>().join(" ");
            it.defer(src);
            Ok(Value::Void)
        }
        "loadPluginLanguageResources" => {
            // A plug-in's display strings: a .pres.mel beside it is sourced when this install has one.
            need(2)?;
            let file = s(&a[1]);
            if let Some(path) = resolve_source(&file) {
                let text = std::fs::read_to_string(&path).map_err(|e| Flow::Error(format!("{file}: {e}")))?;
                dup_warnings(it, &text, &path.to_string_lossy());
                it.run_quiet(&text, Some(&path.to_string_lossy()))?;
            }
            Ok(Value::Void)
        }
        "source" => {
            need(1)?;
            let file = s(&a[0]);
            let Some(path) = resolve_source(&file) else {
                // A script that comes with Aztek, by its file name, after the user's own as for a call.
                let stem = file.strip_suffix(".mel").unwrap_or(&file);
                if !stem.contains(['/', '\\']) {
                    if let Some((shown, text)) = super::bundled::file(stem) {
                        dup_warnings(it, text, &shown);
                        it.run_quiet(text, Some(&shown))?;
                        return Ok(Value::Void);
                    }
                }
                return err(format!("Cannot find file \"{file}\" for source statement."));
            };
            let text = std::fs::read_to_string(&path).map_err(|e| Flow::Error(format!("{file}: {e}")))?;
            dup_warnings(it, &text, &path.to_string_lossy());
            it.run_quiet(&text, Some(&path.to_string_lossy()))?;
            Ok(Value::Void)
        }
        "error" | "warning" => {
            // -noContext, -showLineNumber and -showLineNumber's value say how to word the message, which is plain here.
            let msg = a.iter().rev().find(|v| !matches!(v, Value::Str(t) if t.starts_with('-'))).or(a.last()).map(s).unwrap_or_default();
            if name == "error" {
                return err(msg);
            }
            it.flush_print();
            it.core.push(format!("// Warning: {msg} //"), LineKind::Warning);
            Ok(Value::Void)
        }
        "python" => {
            need(1)?;
            it.flush_print();
            let j = crate::core::python_from_mel(it.core, &s(&a[0]))?;
            Ok(Value::from_json(&j))
        }
        "whatIs" => {
            need(1)?;
            let w = s(&a[0]);
            if let Some(v) = w.strip_prefix('$') {
                return Ok(Value::Str(match it.var_type(v) {
                    Some(t) => format!("{} variable", t.name()),
                    None => "Unknown".into(),
                }));
            }
            // A script file named with its extension, as the reference's scripts pass it to whatIs:
            // `whatIs Activate_Tool.mel` gives the path the script's own loader needs.
            if w.ends_with(".mel") {
                if let Some(path) = find_script(&w) {
                    return Ok(Value::Str(format!("Script found in: {}", path.display())));
                }
                if let Some((file, _)) = super::bundled::script(w.strip_suffix(".mel").unwrap_or(&w)) {
                    return Ok(Value::Str(format!("Script found in: {file}")));
                }
                return Ok(Value::Str("Unknown".into()));
            }
            // The reference sources its startup scripts as it starts: theirs are procedures already (#171).
            if it.proc_file(&w).is_none() && find_script(&w).is_none() && super::bundled::at_startup(&w) {
                it.auto_source(&w)?;
            }
            if let Some(file) = it.proc_file(&w) {
                return Ok(Value::Str(match file {
                    Some(f) => format!("Procedure found in: {f}"),
                    None => "Procedure entered interactively.".into(),
                }));
            }
            if crate::core::UI_COMMANDS.iter().any(|(n, _)| *n == w) {
                return Ok(Value::Str("Run Time Command".into()));
            }
            if it.is_command(&w) || NAMES.contains(&w.as_str()) || super::builtins_sys::NAMES.contains(&w.as_str()) || w == "alias" {
                return Ok(Value::Str("Command".into()));
            }
            Ok(Value::Str(match find_script(&w) {
                Some(p) => format!("Script found in: {}", p.display()),
                None => match super::bundled::script(&w) {
                    Some((file, _)) => format!("Script found in: {file}"),
                    None => "Unknown".into(),
                },
            }))
        }
        "exists" => {
            need(1)?;
            let w = s(&a[0]);
            Ok(Value::Int((it.is_proc(&w) || it.is_command(&w) || NAMES.contains(&w.as_str()) || super::builtins_sys::NAMES.contains(&w.as_str()) || find_script(&w).is_some() || super::bundled::script(&w).is_some() || crate::runtime_names::find(&w).is_some()) as i32))
        }
        // A script of the reference's, here a built-in: the version as a number, for tools that branch on it.
        "getApplicationVersionAsFloat" => Ok(Value::Float(aztek_core::REFERENCE_VERSION.parse().unwrap_or(0.0))),
        "env" => {
            need(0)?;
            Ok(vs(it.global_names()))
        }
        "getenv" => {
            need(1)?;
            Ok(Value::Str(std::env::var(s(&a[0])).unwrap_or_default()))
        }
        "putenv" => {
            need(2)?;
            let k = s(&a[0]);
            if k.is_empty() || k.contains('=') || k.contains('\0') || s(&a[1]).contains('\0') {
                return err("putenv: invalid variable name or value.");
            }
            std::env::set_var(k, s(&a[1]));
            Ok(Value::Void)
        }
        "catch" | "catchQuiet" => Ok(Value::Int(0)),

        // Strings.
        "size" => {
            need(1)?;
            match &a[0] {
                Value::Int(_) | Value::Float(_) | Value::Vector(_) | Value::Matrix(..) | Value::Void => err("Wrong type of argument on call to size."),
                v => Ok(Value::Int(v.len() as i32)),
            }
        }
        "sizeBytes" => {
            need(1)?;
            Ok(Value::Int(s(&a[0]).len() as i32))
        }
        "substring" => {
            need(3)?;
            let t = s(&a[0]);
            let start = a[1].to_int().max(1) as usize;
            let end = a[2].to_int().max(0) as usize;
            Ok(Value::Str(chars_between(&t, start - 1, end)))
        }
        "tokenize" | "tokenizeList" => {
            if !(1..=3).contains(&n) {
                return Err(wrong(name));
            }
            // tokenize(text), tokenize(text, buffer), tokenize(text, separators, buffer)
            let t = s(&a[0]);
            let seps = if n == 3 { Some(s(&a[1])) } else if n == 2 && !a[1].is_array() { Some(s(&a[1])) } else { None };
            let parts = tokenize(&t, seps.as_deref());
            let count = parts.len() as i32;
            if name == "tokenizeList" {
                return Ok(vs(parts));
            }
            if n >= 2 {
                a[n - 1] = vs(parts);
            }
            Ok(Value::Int(count))
        }
        "match" => {
            need(2)?;
            let t = s(&a[1]);
            Ok(Value::Str(match regex_find(&s(&a[0]), &t).map_err(Flow::Error)? {
                Some((x, y)) => chars_between(&t, x, y),
                None => String::new(),
            }))
        }
        "gmatch" => {
            need(2)?;
            Ok(Value::Int(glob(&s(&a[1]), &s(&a[0])) as i32))
        }
        "substitute" => {
            need(3)?;
            let t = s(&a[1]);
            Ok(Value::Str(match regex_find(&s(&a[0]), &t).map_err(Flow::Error)? {
                Some((x, y)) => {
                    let mut o = chars_between(&t, 0, x);
                    o.push_str(&s(&a[2]));
                    o.extend(t.chars().skip(y));
                    o
                }
                None => t,
            }))
        }
        "substituteAllString" => {
            need(3)?;
            let (t, from, to) = (s(&a[0]), s(&a[1]), s(&a[2]));
            Ok(Value::Str(if from.is_empty() { t } else { t.replace(&from, &to) }))
        }
        "strip" => {
            need(1)?;
            Ok(Value::Str(s(&a[0]).trim().to_string()))
        }
        "toupper" => {
            need(1)?;
            Ok(Value::Str(s(&a[0]).to_uppercase()))
        }
        "tolower" => {
            need(1)?;
            Ok(Value::Str(s(&a[0]).to_lowercase()))
        }
        "startsWith" => {
            need(2)?;
            Ok(Value::Int(s(&a[0]).starts_with(&s(&a[1])) as i32))
        }
        "endsWith" => {
            need(2)?;
            Ok(Value::Int(s(&a[0]).ends_with(&s(&a[1])) as i32))
        }
        "strcmp" => {
            need(2)?;
            Ok(Value::Int(s(&a[0]).cmp(&s(&a[1])) as i32))
        }
        "stringArrayToString" | "intArrayToString" | "floatArrayToString" => {
            need(2)?;
            Ok(Value::Str(strs(&a[0]).join(&s(&a[1]))))
        }
        "stringToStringArray" => {
            need(2)?;
            Ok(vs(tokenize(&s(&a[0]), Some(&s(&a[1])))))
        }
        "stringArrayContains" => {
            need(2)?;
            let w = s(&a[0]);
            Ok(Value::Int(strs(&a[1]).contains(&w) as i32))
        }
        "stringArrayCount" => {
            need(2)?;
            let w = s(&a[0]);
            Ok(Value::Int(strs(&a[1]).iter().filter(|x| **x == w).count() as i32))
        }
        "stringArrayFind" => {
            need(3)?;
            let w = s(&a[0]);
            let start = a[1].to_int().max(0) as usize;
            Ok(Value::Int(strs(&a[2]).iter().skip(start).position(|x| *x == w).map(|p| (p + start) as i32).unwrap_or(-1)))
        }
        "stringArrayRemove" => {
            need(2)?;
            let gone = strs(&a[0]);
            Ok(vs(strs(&a[1]).into_iter().filter(|x| !gone.contains(x)).collect()))
        }
        "stringArrayRemoveExact" => {
            need(2)?;
            let mut list = strs(&a[1]);
            for g in strs(&a[0]) {
                if let Some(p) = list.iter().position(|x| *x == g) {
                    list.remove(p);
                }
            }
            Ok(vs(list))
        }
        "stringArrayRemoveDuplicates" => {
            need(1)?;
            let mut seen = std::collections::HashSet::new();
            Ok(vs(strs(&a[0]).into_iter().filter(|x| seen.insert(x.clone())).collect()))
        }
        "stringArrayCatenate" => {
            need(2)?;
            let mut o = strs(&a[0]);
            o.extend(strs(&a[1]));
            Ok(vs(o))
        }
        "stringArrayReverse" => {
            need(1)?;
            let mut o = strs(&a[0]);
            o.reverse();
            Ok(vs(o))
        }
        "stringArrayInsertAtIndex" => {
            need(3)?;
            let at = a[0].to_int();
            let mut list = strs(&a[1]);
            if at < 0 {
                return Ok(Value::Int(0));
            }
            list.insert((at as usize).min(list.len()), s(&a[2]));
            a[1] = vs(list);
            Ok(Value::Int(1))
        }
        "intArrayInsertAtIndex" => {
            need(3)?;
            let at = a[0].to_int();
            let Value::IntArr(mut list) = a[1].coerce(Ty::IntArr)? else { return Ok(Value::Int(0)) };
            if at < 0 {
                return Ok(Value::Int(0));
            }
            list.insert((at as usize).min(list.len()), a[2].to_int());
            a[1] = Value::IntArr(list);
            Ok(Value::Int(1))
        }
        "floatArrayInsertAtIndex" => {
            need(3)?;
            let at = a[0].to_int();
            let Value::FloatArr(mut list) = a[1].coerce(Ty::FloatArr)? else { return Ok(Value::Int(0)) };
            if at < 0 {
                return Ok(Value::Int(0));
            }
            list.insert((at as usize).min(list.len()), a[2].to_float());
            a[1] = Value::FloatArr(list);
            Ok(Value::Int(1))
        }
        "startString" => {
            need(2)?;
            let t = s(&a[0]);
            let k = a[1].to_int().max(0) as usize;
            Ok(Value::Str(t.chars().take(k).collect()))
        }
        "endString" => {
            need(2)?;
            let t = s(&a[0]);
            let k = a[1].to_int().max(0) as usize;
            let len = t.chars().count();
            Ok(Value::Str(t.chars().skip(len.saturating_sub(k)).collect()))
        }
        "capitalizeString" => {
            need(1)?;
            let t = s(&a[0]);
            let mut c = t.chars();
            Ok(Value::Str(match c.next() {
                Some(f) => f.to_uppercase().chain(c).collect(),
                None => String::new(),
            }))
        }
        "shortNameOf" => {
            need(1)?;
            let t = s(&a[0]);
            Ok(Value::Str(t.rsplit('|').next().unwrap_or(&t).to_string()))
        }
        "rootOf" => {
            need(1)?;
            let t = s(&a[0]);
            let t = t.split('.').next().unwrap_or("");
            Ok(Value::Str(t.split('|').find(|p| !p.is_empty()).unwrap_or("").to_string()))
        }
        "longNameOf" => {
            need(1)?;
            let t = s(&a[0]);
            let g = &it.core.s.graph;
            Ok(Value::Str(match g.find(&t) {
                Ok(Some(id)) => g.full_path(id),
                _ => String::new(),
            }))
        }
        "basename" => {
            need(2)?;
            let t = s(&a[0]);
            let b = t.rsplit(['/', '\\']).next().unwrap_or(&t).to_string();
            let suffix = s(&a[1]);
            Ok(Value::Str(if !suffix.is_empty() && b.ends_with(&suffix) { b[..b.len() - suffix.len()].to_string() } else { b }))
        }
        "dirname" => {
            need(1)?;
            // The reference's scripts build paths from whatIs' answer with `substitute "Script found
            // in:" ...`, which leaves a space before the path; a directory made from it must not keep
            // that space, or the file command cannot open the result.
            let t = s(&a[0]);
            let t = t.trim();
            Ok(Value::Str(match t.rfind(['/', '\\']) {
                Some(p) => t[..p].to_string(),
                None => String::new(),
            }))
        }
        "fromNativePath" => {
            need(1)?;
            Ok(Value::Str(s(&a[0]).replace('\\', "/")))
        }
        "toNativePath" => {
            need(1)?;
            let t = s(&a[0]);
            Ok(Value::Str(if cfg!(windows) { t.replace('/', "\\") } else { t }))
        }
        "encodeString" => {
            need(1)?;
            Ok(Value::Str(s(&a[0]).replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\t', "\\t")))
        }
        "isValidString" => {
            need(2)?;
            let t = s(&a[0]);
            let whole = match regex_find(&s(&a[1]), &t).map_err(Flow::Error)? {
                Some((0, e)) => e == t.chars().count(),
                _ => false,
            };
            Ok(Value::Int(whole as i32))
        }
        "isValidObjectName" => {
            need(1)?;
            let t = s(&a[0]);
            let mut c = t.chars();
            let ok = c.next().is_some_and(|f| f.is_ascii_alphabetic() || f == '_') && c.all(|x| x.is_ascii_alphanumeric() || x == '_');
            Ok(Value::Int(ok as i32))
        }
        "formValidObjectName" => {
            need(1)?;
            let t: String = s(&a[0]).chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).collect();
            Ok(Value::Str(if t.starts_with(|c: char| c.is_ascii_digit()) { format!("_{t}") } else { t }))
        }

        // Math with more than one float.
        "abs" => {
            need(1)?;
            Ok(match &a[0] {
                Value::Int(i) => Value::Int(i.wrapping_abs()),
                Value::Vector(v) => Value::Vector([v[0].abs(), v[1].abs(), v[2].abs()]),
                v => Value::Float(v.to_float().abs()),
            })
        }
        "atan2" | "atan2d" | "pow" | "fmod" | "hypot" => {
            need(2)?;
            let (x, y) = (a[0].to_float(), a[1].to_float());
            Ok(Value::Float(match name {
                "atan2" => x.atan2(y),
                "atan2d" => x.atan2(y).to_degrees(),
                "pow" => x.powf(y),
                "fmod" => {
                    if y == 0.0 {
                        return err("Attempt to divide by zero.");
                    }
                    x % y
                }
                _ => x.hypot(y),
            }))
        }
        "min" | "max" => {
            need(2)?;
            let pick_first = if name == "min" { a[0].to_float() <= a[1].to_float() } else { a[0].to_float() >= a[1].to_float() };
            if int_like(&a[0], &a[1]) {
                return Ok(if pick_first { a[0].clone() } else { a[1].clone() });
            }
            if let (Value::Vector(x), Value::Vector(y)) = (&a[0], &a[1]) {
                let f: fn(f64, f64) -> f64 = if name == "min" { f64::min } else { f64::max };
                return Ok(Value::Vector([f(x[0], y[0]), f(x[1], y[1]), f(x[2], y[2])]));
            }
            Ok(Value::Float(if pick_first { a[0].to_float() } else { a[1].to_float() }))
        }
        // clamp(min, max, value)
        "clamp" => {
            need(3)?;
            let (lo, hi, x) = (a[0].to_float(), a[1].to_float(), a[2].to_float());
            Ok(Value::Float(if x < lo {
                lo
            } else if x > hi {
                hi
            } else {
                x
            }))
        }
        "sign" => {
            need(1)?;
            Ok(match &a[0] {
                Value::Int(i) => Value::Int(i.signum()),
                v => {
                    let f = v.to_float();
                    Value::Float(if f > 0.0 {
                        1.0
                    } else if f < 0.0 {
                        -1.0
                    } else {
                        0.0
                    })
                }
            })
        }
        // A stream named first: rand "s" 1, seed "s" 4.
        "rand" | "seed" if n >= 2 && matches!(a[0], Value::Str(_)) => {
            let stream = s(&a.remove(0));
            let st = &mut it.core.mel_state;
            let own = *st.streams.entry(stream.clone()).or_insert(0x2545_F491_4F6C_DD1D);
            let default = std::mem::replace(&mut st.rng, own);
            let r = run(it, name, a);
            let st = &mut it.core.mel_state;
            let now = std::mem::replace(&mut st.rng, default);
            st.streams.insert(stream, now);
            r
        }
        // rand(max), rand(min, max), rand(<<vector>>)
        "rand" => match n {
            1 => {
                if let Value::Vector(v) = &a[0] {
                    let v = *v;
                    return Ok(Value::Vector([next_rand(it) * v[0], next_rand(it) * v[1], next_rand(it) * v[2]]));
                }
                Ok(Value::Float(next_rand(it) * a[0].to_float()))
            }
            2 => {
                if let (Value::Vector(lo), Value::Vector(hi)) = (&a[0], &a[1]) {
                    let (lo, hi) = (*lo, *hi);
                    let mut o = [0.0; 3];
                    for i in 0..3 {
                        o[i] = lo[i] + next_rand(it) * (hi[i] - lo[i]);
                    }
                    return Ok(Value::Vector(o));
                }
                let (lo, hi) = (a[0].to_float(), a[1].to_float());
                Ok(Value::Float(lo + next_rand(it) * (hi - lo)))
            }
            _ => Err(wrong(name)),
        },
        "seed" => {
            need(1)?;
            // Spread the seed over the bits; xorshift can't start from zero.
            let k = (a[0].to_int() as u32 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
            it.core.mel_state.rng = k;
            next_rand(it);
            Ok(Value::Void)
        }
        "mag" => {
            need(1)?;
            Ok(Value::Float(v_mag(a[0].to_vector())))
        }
        "dot" => {
            need(2)?;
            Ok(Value::Float(v_dot(a[0].to_vector(), a[1].to_vector())))
        }
        "cross" => {
            need(2)?;
            let (x, y) = (a[0].to_vector(), a[1].to_vector());
            Ok(Value::Vector([x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]]))
        }
        "unit" => {
            need(1)?;
            let v = a[0].to_vector();
            let m = v_mag(v);
            Ok(Value::Vector(if m == 0.0 { [0.0; 3] } else { [v[0] / m, v[1] / m, v[2] / m] }))
        }
        "angle" => {
            need(2)?;
            let (x, y) = (a[0].to_vector(), a[1].to_vector());
            let m = v_mag(x) * v_mag(y);
            Ok(Value::Float(if m == 0.0 { 0.0 } else { (v_dot(x, y) / m).clamp(-1.0, 1.0).acos() }))
        }
        "linstep" => {
            need(3)?;
            Ok(Value::Float(step(a[0].to_float(), a[1].to_float(), a[2].to_float())))
        }
        "smoothstep" => {
            need(3)?;
            let t = step(a[0].to_float(), a[1].to_float(), a[2].to_float());
            Ok(Value::Float(t * t * (3.0 - 2.0 * t)))
        }

        // Arrays.
        "sort" => {
            need(1)?;
            Ok(match &a[0] {
                Value::IntArr(x) => {
                    let mut o = x.clone();
                    o.sort();
                    Value::IntArr(o)
                }
                Value::FloatArr(x) => {
                    let mut o = x.clone();
                    o.sort_by(f64::total_cmp);
                    Value::FloatArr(o)
                }
                Value::StrArr(x) => {
                    let mut o = x.clone();
                    o.sort();
                    Value::StrArr(o)
                }
                v => return err(format!("Cannot sort data of type {}.", v.type_name())),
            })
        }
        "clear" => {
            need(1)?;
            let cleared = a[0].ty().filter(|t| t.is_array()).map(Ty::default_value);
            let Some(c) = cleared else { return err("clear: give an array.") };
            let was = a[0].len();
            a[0] = c;
            Ok(Value::Int(was as i32))
        }
        "appendStringArray" => {
            need(3)?;
            let mut to = strs(&a[0]);
            let count = a[2].to_int().max(0) as usize;
            to.extend(strs(&a[1]).into_iter().take(count));
            a[0] = vs(to);
            Ok(Value::Void)
        }
        "intArrayFind" | "floatArrayFind" => {
            need(3)?;
            let start = a[1].to_int().max(0) as usize;
            let item = a[0].clone();
            Ok(Value::Int(a[2].elements().iter().skip(start).position(|x| same(x, &item)).map(|p| (p + start) as i32).unwrap_or(-1)))
        }
        "intArrayContains" | "floatArrayContains" => {
            need(2)?;
            let item = a[0].clone();
            Ok(Value::Int(a[1].elements().iter().any(|x| same(x, &item)) as i32))
        }
        "intArrayCount" | "floatArrayCount" => {
            need(2)?;
            let item = a[0].clone();
            Ok(Value::Int(a[1].elements().iter().filter(|x| same(x, &item)).count() as i32))
        }
        "intArrayRemove" | "floatArrayRemove" => {
            need(2)?;
            let gone = a[0].elements();
            let kept: Vec<Value> = a[1].elements().into_iter().filter(|x| !gone.iter().any(|g| same(x, g))).collect();
            Ok(if name == "intArrayRemove" { Value::IntArr(kept.iter().map(Value::to_int).collect()) } else { Value::FloatArr(kept.iter().map(Value::to_float).collect()) })
        }
        "intArrayRemoveDuplicates" | "floatArrayRemoveDuplicates" => {
            need(1)?;
            let mut kept: Vec<Value> = Vec::new();
            for x in a[0].elements() {
                if !kept.iter().any(|k| same(k, &x)) {
                    kept.push(x);
                }
            }
            Ok(if name == "intArrayRemoveDuplicates" { Value::IntArr(kept.iter().map(Value::to_int).collect()) } else { Value::FloatArr(kept.iter().map(Value::to_float).collect()) })
        }
        "constrainValue" => {
            need(4)?;
            let (lo, hi, step, x) = (a[0].to_float(), a[1].to_float(), a[2].to_float(), a[3].to_float());
            if x <= lo {
                return Ok(Value::Float(lo));
            }
            if x >= hi {
                return Ok(Value::Float(hi));
            }
            Ok(Value::Float(if step > 0.0 { (lo + ((x - lo) / step).floor() * step).min(hi) } else { x }))
        }
        "crossProduct" => {
            need(4)?;
            let (mut x, mut y) = (three(&a[0]), three(&a[1]));
            if a[2].to_int() != 0 {
                (x, y) = (unit3(x), unit3(y));
            }
            let mut c = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
            if a[3].to_int() != 0 {
                c = unit3(c);
            }
            Ok(Value::FloatArr(c.to_vec()))
        }
        "dotProduct" => {
            need(3)?;
            let (mut x, mut y) = (three(&a[0]), three(&a[1]));
            if a[2].to_int() != 0 {
                (x, y) = (unit3(x), unit3(y));
            }
            Ok(Value::Float(v_dot(x, y)))
        }
        "equivalent" => {
            need(2)?;
            Ok(Value::Int(((a[0].to_float() - a[1].to_float()).abs() <= LINEAR_TOLERANCE) as i32))
        }
        "equivalentTol" => {
            need(3)?;
            Ok(Value::Int(((a[0].to_float() - a[1].to_float()).abs() <= a[2].to_float().abs()) as i32))
        }
        "floatEq" => {
            need(2)?;
            Ok(Value::Int(((a[0].to_float() - a[1].to_float()).abs() <= 0.01) as i32))
        }
        "erf" | "erfc" | "gamma" | "besselj0" | "besselj1" | "bessely0" | "bessely1" => {
            need(1)?;
            let x = a[0].to_float();
            Ok(Value::Float(match name {
                "erf" => libm::erf(x),
                "erfc" => libm::erfc(x),
                // ln|Γ(x)|, as the reference's page says.
                "gamma" => libm::lgamma(x),
                "besselj0" => libm::j0(x),
                "besselj1" => libm::j1(x),
                "bessely0" => libm::y0(x),
                _ => libm::y1(x),
            }))
        }
        "besseljn" | "besselyn" => {
            need(2)?;
            let (order, x) = (a[0].to_int(), a[1].to_float());
            Ok(Value::Float(if name == "besseljn" { libm::jn(order, x) } else { libm::yn(order, x) }))
        }
        "hsv_to_rgb" | "rgb_to_hsv" => {
            need(1)?;
            let v = a[0].to_vector();
            Ok(Value::Vector(if name == "hsv_to_rgb" { hsv_rgb(v[0], v[1], v[2]) } else { rgb_hsv(v) }))
        }
        "maxfloat" => Ok(Value::Float(f64::MAX)),
        "minfloat" => Ok(Value::Float(-f64::MAX)),
        "maxint" => Ok(Value::Int(i32::MAX)),
        "minint" => Ok(Value::Int(i32::MIN)),
        // In place, as the reference's float[] argument is.
        "normalize" => {
            need(1)?;
            let v = three(&a[0]);
            if v_mag(v) == 0.0 {
                return Ok(Value::Int(-1));
            }
            a[0] = Value::FloatArr(unit3(v).to_vec());
            Ok(Value::Int(1))
        }
        // The point (w 1) times the row-major matrix: [1][0] is element 4.
        "pointMatrixMult" => {
            need(2)?;
            let p = three(&a[0]);
            let m: Vec<f64> = a[1].elements().iter().map(Value::to_float).collect();
            if m.len() < 16 {
                return err("pointMatrixMult: the matrix needs 16 values.");
            }
            Ok(Value::FloatArr((0..3).map(|c| p[0] * m[c] + p[1] * m[4 + c] + p[2] * m[8 + c] + m[12 + c]).collect()))
        }
        "randstate" => {
            if n > 1 {
                return Err(wrong(name));
            }
            let st = &it.core.mel_state;
            let x = if n == 1 { st.streams.get(&s(&a[0])).copied().unwrap_or(st.rng) } else { st.rng };
            Ok(Value::Vector([((x >> 43) & 0xF_FFFF) as f64, ((x >> 22) & 0xF_FFFF) as f64, ((x >> 1) & 0xF_FFFF) as f64]))
        }
        "delrandstr" => {
            need(1)?;
            let pattern = s(&a[0]);
            let st = &mut it.core.mel_state;
            let gone: Vec<String> = st.streams.keys().filter(|k| glob(&pattern, k)).cloned().collect();
            for k in &gone {
                st.streams.remove(k);
            }
            Ok(Value::Int(gone.len() as i32))
        }
        "containsMultibyte" => {
            need(1)?;
            Ok(Value::Int(!s(&a[0]).is_ascii() as i32))
        }
        // Copies into the second array, in place.
        "copyArray" => {
            need(3)?;
            let src: Vec<f64> = a[0].elements().iter().map(Value::to_float).collect();
            let mut dst: Vec<f64> = a[1].elements().iter().map(Value::to_float).collect();
            let count = a[2].to_int().max(0) as usize;
            if dst.len() < count {
                dst.resize(count, 0.0);
            }
            for (i, d) in dst.iter_mut().enumerate().take(count) {
                *d = src.get(i).copied().unwrap_or(0.0);
            }
            a[1] = Value::FloatArr(dst);
            Ok(Value::Int(1))
        }
        "interToUI" => {
            need(1)?;
            Ok(Value::Str(inter_to_ui(&s(&a[0]))))
        }
        "nodeAttrJoin" => {
            need(2)?;
            let (node, attr) = (s(&a[0]), s(&a[1]));
            Ok(Value::Str(if attr.starts_with('.') { format!("{node}{attr}") } else { format!("{node}.{attr}") }))
        }
        // The array changes as well as coming back, as the reference's third example shows.
        "stringArrayAddPrefix" => {
            need(2)?;
            let p = s(&a[1]);
            let o: Vec<String> = strs(&a[0]).into_iter().map(|x| format!("{p}{x}")).collect();
            a[0] = vs(o.clone());
            Ok(vs(o))
        }
        "stringArrayRemovePrefix" => {
            need(2)?;
            let p = s(&a[1]);
            Ok(vs(strs(&a[0]).into_iter().map(|x| x.strip_prefix(p.as_str()).map(str::to_string).unwrap_or(x)).collect()))
        }
        "stringArrayDuplicates" => {
            need(1)?;
            let all = strs(&a[0]);
            let mut o: Vec<String> = all.iter().filter(|x| all.iter().filter(|y| y == x).count() > 1).cloned().collect();
            o.sort();
            o.dedup();
            Ok(vs(o))
        }
        "stringArrayIntersection" => {
            need(2)?;
            let other = strs(&a[1]);
            let mut o: Vec<String> = Vec::new();
            for x in strs(&a[0]) {
                if other.contains(&x) && !o.contains(&x) {
                    o.push(x);
                }
            }
            Ok(vs(o))
        }
        "floatArrayRemoveAtIndex" | "intArrayRemoveAtIndex" => {
            need(2)?;
            let i = a[0].to_int();
            let mut list = a[1].elements();
            if i < 0 || i as usize >= list.len() {
                return Ok(Value::Int(0));
            }
            list.remove(i as usize);
            a[1] = if name == "intArrayRemoveAtIndex" { Value::IntArr(list.iter().map(Value::to_int).collect()) } else { Value::FloatArr(list.iter().map(Value::to_float).collect()) };
            Ok(Value::Int(1))
        }
        _ => err(format!("Cannot find procedure \"{name}\".")),
    }
}
