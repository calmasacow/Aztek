//! treeView: a script-built tree of named items, each with a label, colours and a row of buttons.
//!
//! The items live in the control's `__tree` flag, one object each in tree order (name, parent, label, selection,
//! expansion, colours, buttons), so the shell redraws the tree from it whenever it changes. Items are added, removed,
//! selected and styled with -e; -q asks about one item (-children, -itemExists, -itemParent, -isLeaf, -itemSelected,
//! -isItemExpanded, -itemIndex) or the selection (-selectItem). What the user does comes back as `__tree*` events,
//! handled here with the core at hand so a MEL callback's result can say yes or no: -selectCommand returning 0 keeps an
//! item's selection as it was, -editLabelCommand returns the item's new name.

use aztek_ops::{fail, Args, CmdResult, CommandError};
use aztek_scene::Session;
use serde_json::{json, Map, Value};

use crate::core::Core;
use crate::scriptui::{callback_value, command_for, control_full_path, control_kind, control_prop, model_edit};

pub(crate) const TREE: &str = "treeView";

/// treeView's own flags, in the form `scriptui`'s kind table takes (aN: N values a use, used more than once).
pub(crate) const FLAGS: &str = "addItem:ai:a2 insertItem:ii:a3 removeItem:ri:a1 removeAll:ra:b clearSelection:cs:b selectItem:si:a2 \
     expandItem:ei:a2 showItem:shi:a1 displayLabel:dl:a2 displayLabelSuffix:dls:a2 textColor:tc:a4 labelBackgroundColor:lbc:a4 \
     font:fn:a2 fontFace:ff:a2 enableLabel:enl:a2 highlite:hl:a2 highliteColor:hc:a4 borderHighlite:bh:a2 \
     borderHighliteColor:bcl:a4 ornament:orn:a4 ornamentColor:orc:a4 itemAnnotation:ia:a2 itemVisible:iv:a2 image:i:a3 \
     buttonState:bst:a3 buttonStyle:bs:a3 buttonTextIcon:bti:a3 buttonTooltip:btp:a3 buttonVisible:bvf:a3 enableButton:eb:a3 \
     buttonErase:bef:a2 buttonTransparencyColor:btc:a5 buttonTransparencyOverride:bto:a3 pressCommand:pc:a2 \
     rightPressCommand:rpc:a2 numberOfButtons:nb:a attachButtonRight:abr:a hideButtons:hb:b flatButton:fb:a \
     allowMultiSelection:ams:b allowReparenting:arp:b allowDragAndDrop:adr:b allowHiddenParents:ahp:b reverseTreeOrder:rto:b \
     enableKeys:enk:b ignoreButtonClick:ibc:a3 selectionColor:scl:a4 verticalScrollPosition:vsp:a emptyLabel:el:a \
     selectCommand:sc:a selectionChangedCommand:scc:a itemDblClickCommand:idc:a itemDblClickCommand2:dc2:a \
     editLabelCommand:elc:a expandCollapseCommand:ecc:a dragAndDropCommand:dad:a contextMenuCommand:cmc:a \
     itemRenamedCommand:irc:a children:ch:a itemExists:iex:a itemParent:ip:a isLeaf:il:a itemSelected:isl:a \
     isItemExpanded:iie:a itemIndex:idx:a item:it:a select:sl:a";

/// Flags that change items rather than the control: handled here, never stored as they are.
const ITEM_FLAGS: &[&str] = &[
    "addItem", "insertItem", "removeItem", "removeAll", "clearSelection", "selectItem", "expandItem", "showItem", "displayLabel", "displayLabelSuffix", "textColor",
    "labelBackgroundColor", "font", "fontFace", "enableLabel", "highlite", "highliteColor", "borderHighlite", "borderHighliteColor", "ornament", "ornamentColor",
    "itemAnnotation", "itemVisible", "image", "buttonState", "buttonStyle", "buttonTextIcon", "buttonTooltip", "buttonVisible", "enableButton", "buttonErase",
    "buttonTransparencyColor", "buttonTransparencyOverride", "pressCommand", "rightPressCommand", "ignoreButtonClick", "children", "itemExists", "itemParent",
    "isLeaf", "itemSelected", "isItemExpanded", "itemIndex", "item", "select",
];


const EV_SELECT: &str = "__treeSelect";
const EV_EXPAND: &str = "__treeExpand";
const EV_DOUBLE: &str = "__treeDouble";
const EV_BUTTON: &str = "__treeButton";
const EV_EDIT: &str = "__treeEdit";

pub(crate) fn is_mine(cmd: &str) -> bool {
    cmd == TREE
}

fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Bool(b) => (*b as i32).to_string(),
        o => o.to_string(),
    }
}

fn number(v: &Value) -> f64 {
    v.as_f64().or_else(|| v.as_bool().map(|b| b as i32 as f64)).or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())).unwrap_or(0.0)
}

fn truth(v: &Value) -> bool {
    number(v) != 0.0 || v.as_str().is_some_and(|s| matches!(s, "true" | "on" | "yes"))
}

fn flat(v: &Value) -> Vec<Value> {
    match v {
        Value::Array(a) => a.iter().flat_map(flat).collect(),
        o => vec![o.clone()],
    }
}

fn err(m: String) -> CommandError {
    CommandError::new(m)
}

fn named(a: &Args) -> Result<String, CommandError> {
    let Some(n) = a.pos_str(0) else { return Err(err(format!("{TREE}: name a control."))) };
    control_full_path(n).filter(|p| control_kind(p).as_deref() == Some(TREE)).ok_or_else(|| err(format!("{TREE}: Object '{n}' not found.")))
}

fn items_of(path: &str) -> Vec<Map<String, Value>> {
    control_prop(path, "__tree").and_then(|v| v.as_array().cloned()).unwrap_or_default().into_iter().filter_map(|v| v.as_object().cloned()).collect()
}

fn name_of(it: &Map<String, Value>) -> String {
    it.get("name").map(text).unwrap_or_default()
}

fn parent_of(it: &Map<String, Value>) -> String {
    it.get("parent").map(text).unwrap_or_default()
}

fn find(items: &[Map<String, Value>], name: &str) -> Option<usize> {
    items.iter().position(|it| name_of(it) == name)
}

/// The item and everything under it, as indices.
fn subtree(items: &[Map<String, Value>], name: &str) -> Vec<usize> {
    let mut names = vec![name.to_string()];
    let mut out = Vec::new();
    let mut i = 0;
    while i < names.len() {
        let n = names[i].clone();
        for (k, it) in items.iter().enumerate() {
            if name_of(it) == n {
                out.push(k);
            }
            if parent_of(it) == n {
                names.push(name_of(it));
            }
        }
        i += 1;
    }
    out.sort_unstable();
    out.dedup();
    out
}

fn children(items: &[Map<String, Value>], parent: &str) -> Vec<String> {
    items.iter().filter(|it| parent_of(it) == parent).map(name_of).collect()
}

/// A button of an item, from 1, made with its defaults when it isn't there yet.
fn button<'a>(it: &'a mut Map<String, Value>, b: usize) -> &'a mut Map<String, Value> {
    let buttons = it.entry("buttons").or_insert_with(|| json!([]));
    if !buttons.is_array() {
        *buttons = json!([]);
    }
    let list = buttons.as_array_mut().unwrap();
    while list.len() < b.max(1) {
        list.push(json!({"state": "buttonUp", "style": "pushButton", "text": "", "tooltip": "", "visible": true, "enable": true}));
    }
    list[b.max(1) - 1].as_object_mut().unwrap()
}

fn new_item(name: &str, parent: &str) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("name".into(), json!(name));
    m.insert("parent".into(), json!(parent));
    m.insert("selected".into(), json!(false));
    m.insert("expanded".into(), json!(false));
    m.insert("visible".into(), json!(true));
    m
}

/// The flags that change items, applied in a set order so one call can add items and then select or style them.
fn apply_items(path: &str, a: &Args) -> Result<bool, CommandError> {
    let multi = control_prop(path, "allowMultiSelection").is_some_and(|v| truth(&v));
    let mut items = items_of(path);
    let before = items.clone();
    let uses = |k: &str, n: usize| -> Vec<Vec<Value>> { a.get(k).map(|v| flat(v).chunks(n).filter(|c| c.len() == n).map(<[Value]>::to_vec).collect()).unwrap_or_default() };
    let missing = |n: &str| err(format!("{TREE}: item '{n}' not found."));

    if a.bool("removeAll") {
        items.clear();
    }
    for u in uses("removeItem", 1) {
        let n = text(&u[0]);
        let gone = subtree(&items, &n);
        if gone.is_empty() {
            return Err(missing(&n));
        }
        for i in gone.into_iter().rev() {
            items.remove(i);
        }
    }
    for u in uses("addItem", 2) {
        let (n, p) = (text(&u[0]), text(&u[1]));
        if find(&items, &n).is_some() {
            return Err(err(format!("{TREE}: an item '{n}' is already there.")));
        }
        if !p.is_empty() && find(&items, &p).is_none() {
            return Err(missing(&p));
        }
        // After the parent's last descendant, so the list stays in tree order.
        let at = if p.is_empty() { items.len() } else { subtree(&items, &p).last().map_or(items.len(), |l| l + 1) };
        items.insert(at, new_item(&n, &p));
    }
    for u in uses("insertItem", 3) {
        let (n, p, idx) = (text(&u[0]), text(&u[1]), number(&u[2]).max(0.0) as usize);
        if find(&items, &n).is_some() {
            return Err(err(format!("{TREE}: an item '{n}' is already there.")));
        }
        if !p.is_empty() && find(&items, &p).is_none() {
            return Err(missing(&p));
        }
        let siblings = children(&items, &p);
        let at = match siblings.get(idx) {
            Some(s) => find(&items, s).unwrap(),
            None if p.is_empty() => items.len(),
            None => subtree(&items, &p).last().map_or(items.len(), |l| l + 1),
        };
        items.insert(at, new_item(&n, &p));
    }

    // (flag, values a use, the item's key, how the rest is kept)
    for (flag, n, key) in [
        ("displayLabel", 2, "label"),
        ("displayLabelSuffix", 2, "suffix"),
        ("font", 2, "font"),
        ("fontFace", 2, "fontFace"),
        ("enableLabel", 2, "enableLabel"),
        ("highlite", 2, "highlite"),
        ("borderHighlite", 2, "borderHighlite"),
        ("itemAnnotation", 2, "annotation"),
        ("itemVisible", 2, "visible"),
        ("expandItem", 2, "expanded"),
        ("textColor", 4, "textColor"),
        ("labelBackgroundColor", 4, "labelBackgroundColor"),
        ("highliteColor", 4, "highliteColor"),
        ("borderHighliteColor", 4, "borderHighliteColor"),
        ("ornament", 4, "ornament"),
        ("ornamentColor", 4, "ornamentColor"),
    ] {
        for u in uses(flag, n) {
            let name = text(&u[0]);
            let Some(i) = find(&items, &name) else { return Err(missing(&name)) };
            let v = match flag {
                "displayLabel" | "displayLabelSuffix" | "font" | "itemAnnotation" => json!(text(&u[1])),
                "fontFace" => json!(number(&u[1]) as i64),
                "textColor" | "labelBackgroundColor" | "highliteColor" | "borderHighliteColor" | "ornamentColor" => json!(u[1..].iter().map(|x| number(x).clamp(0.0, 1.0)).collect::<Vec<_>>()),
                "ornament" => json!([truth(&u[1]), truth(&u[2]), number(&u[3]) as i64]),
                _ => json!(truth(&u[1])),
            };
            items[i].insert(key.to_string(), v);
        }
    }

    // The buttons: (item, button from 1, value).
    for (flag, n, key) in [
        ("buttonState", 3, "state"),
        ("buttonStyle", 3, "style"),
        ("buttonTextIcon", 3, "text"),
        ("buttonTooltip", 3, "tooltip"),
        ("buttonVisible", 3, "visible"),
        ("enableButton", 3, "enable"),
        ("image", 3, "image"),
        ("buttonTransparencyOverride", 3, "transparencyOverride"),
        ("ignoreButtonClick", 3, "ignoreClick"),
        ("buttonTransparencyColor", 5, "transparencyColor"),
    ] {
        for u in uses(flag, n) {
            let name = text(&u[0]);
            let Some(i) = find(&items, &name) else { return Err(missing(&name)) };
            let b = number(&u[1]).max(1.0) as usize;
            let v = match flag {
                "buttonState" => {
                    let s = text(&u[2]);
                    if !matches!(s.as_str(), "buttonUp" | "buttonDown" | "buttonThirdState") {
                        return Err(err(format!("{TREE}: -buttonState is buttonUp, buttonDown or buttonThirdState, not {s}.")));
                    }
                    json!(s)
                }
                "buttonStyle" => {
                    let s = text(&u[2]);
                    if !matches!(s.as_str(), "pushButton" | "2StateButton" | "3StateButton") {
                        return Err(err(format!("{TREE}: -buttonStyle is pushButton, 2StateButton or 3StateButton, not {s}.")));
                    }
                    json!(s)
                }
                "buttonVisible" | "enableButton" | "buttonTransparencyOverride" | "ignoreButtonClick" => json!(truth(&u[2])),
                "buttonTransparencyColor" => json!(u[2..].iter().map(|x| number(x).clamp(0.0, 1.0)).collect::<Vec<_>>()),
                _ => json!(text(&u[2])),
            };
            button(&mut items[i], b).insert(key.to_string(), v);
        }
    }
    for u in uses("buttonErase", 2) {
        let name = text(&u[0]);
        let Some(i) = find(&items, &name) else { return Err(missing(&name)) };
        if truth(&u[1]) {
            items[i].remove("buttons");
        }
    }

    if a.bool("clearSelection") {
        for it in items.iter_mut() {
            it.insert("selected".into(), json!(false));
        }
    }
    for u in uses("selectItem", 2) {
        let name = text(&u[0]);
        let Some(i) = find(&items, &name) else { return Err(missing(&name)) };
        let on = truth(&u[1]);
        if on && !multi {
            for it in items.iter_mut() {
                it.insert("selected".into(), json!(false));
            }
        }
        items[i].insert("selected".into(), json!(on));
    }
    // -showItem: the item's parents open so it can be seen.
    for u in uses("showItem", 1) {
        let name = text(&u[0]);
        let Some(i) = find(&items, &name) else { return Err(missing(&name)) };
        let mut p = parent_of(&items[i]);
        while let Some(k) = find(&items, &p) {
            items[k].insert("expanded".into(), json!(true));
            p = parent_of(&items[k]);
        }
    }

    // -pressCommand and -rightPressCommand: one script a button, kept by button number.
    let mut changed = Map::new();
    for flag in ["pressCommand", "rightPressCommand"] {
        let given = uses(flag, 2);
        if given.is_empty() {
            continue;
        }
        let key = format!("__{flag}");
        let mut cbs = control_prop(path, &key).and_then(|v| v.as_object().cloned()).unwrap_or_default();
        for u in given {
            cbs.insert((number(&u[0]).max(1.0) as i64).to_string(), callback_value(&u[1]));
        }
        changed.insert(key, Value::Object(cbs));
    }
    let moved = items != before;
    if moved {
        changed.insert("__tree".into(), Value::Array(items.into_iter().map(Value::Object).collect()));
    }
    if !changed.is_empty() {
        model_edit(path, &changed).map_err(err)?;
    }
    Ok(moved)
}

fn asked(a: &Args) -> Vec<String> {
    let mut out: Vec<String> = a.get("queried").and_then(Value::as_array).map(|q| q.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
    for k in a.flags.keys() {
        if !matches!(k.as_str(), "query" | "queried") && !out.contains(k) {
            out.push(k.clone());
        }
    }
    out
}

fn query(a: &Args) -> CmdResult {
    let keys = asked(a);
    let Some(key) = keys.iter().find(|k| ITEM_FLAGS.contains(&k.as_str())).cloned() else { return command_for(TREE, a) };
    let path = named(a)?;
    let items = items_of(&path);
    let item = a.get(&key).filter(|v| !v.is_boolean() && !v.is_null()).map(text);
    let need = |item: &Option<String>| -> Result<usize, CommandError> {
        let n = item.clone().unwrap_or_default();
        find(&items, &n).ok_or_else(|| err(format!("{TREE}: item '{n}' not found.")))
    };
    Ok(match key.as_str() {
        "children" => {
            let p = item.unwrap_or_default();
            if !p.is_empty() && find(&items, &p).is_none() {
                fail!("{TREE}: item '{p}' not found.");
            }
            json!(children(&items, &p))
        }
        "itemExists" => json!(item.is_some_and(|n| find(&items, &n).is_some())),
        "itemParent" => json!(parent_of(&items[need(&item)?])),
        "isLeaf" => {
            let i = need(&item)?;
            json!(children(&items, &name_of(&items[i])).is_empty())
        }
        "itemSelected" => json!(items[need(&item)?].get("selected").is_some_and(truth)),
        "isItemExpanded" => json!(items[need(&item)?].get("expanded").is_some_and(truth)),
        "itemIndex" => {
            let i = need(&item)?;
            let n = name_of(&items[i]);
            json!(children(&items, &parent_of(&items[i])).iter().position(|x| *x == n).unwrap_or(0))
        }
        "selectItem" | "select" => json!(items.iter().filter(|it| it.get("selected").is_some_and(truth)).map(name_of).collect::<Vec<_>>()),
        "displayLabel" => match item {
            Some(n) => {
                let i = find(&items, &n).ok_or_else(|| err(format!("{TREE}: item '{n}' not found.")))?;
                json!(items[i].get("label").map(text).unwrap_or(n))
            }
            None => json!(items.iter().map(|it| it.get("label").map(text).unwrap_or_else(|| name_of(it))).collect::<Vec<_>>()),
        },
        "itemAnnotation" => json!(items[need(&item)?].get("annotation").map(text).unwrap_or_default()),
        "itemVisible" => json!(items[need(&item)?].get("visible").is_none_or(truth)),
        _ => command_for(TREE, a)?,
    })
}

pub(crate) fn command(_s: &mut Session, a: &Args) -> CmdResult {
    if a.has("defineTemplate") || (a.bool("exists") && !a.bool("edit") && !a.bool("query")) {
        return command_for(TREE, a);
    }
    if a.bool("query") {
        return query(a);
    }
    let mut plain = a.clone();
    plain.flags.retain(|k, _| !ITEM_FLAGS.contains(&k.as_str()));
    let r = command_for(TREE, &plain)?;
    let path = if a.bool("edit") { named(a)? } else { r.as_str().unwrap_or("").to_string() };
    apply_items(&path, a)?;
    Ok(r)
}

// ---------------------------------------------------------------------------------------------------------------------
// What the user did

fn mel_quote(t: &str) -> String {
    format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Runs a callback with these arguments. A MEL script is a procedure name the arguments follow, as the reference calls
/// its treeView callbacks, and gives back its result; Python's runs as a callback and gives none.
fn call(core: &mut Core, cb: &Value, args: &[Value]) -> Option<Value> {
    match cb {
        Value::String(src) if !src.trim().is_empty() => {
            let words: Vec<String> = args.iter().map(|a| if a.is_string() { mel_quote(&text(a)) } else { text(a) }).collect();
            let line = format!("{} {}", src.trim().trim_end_matches(';'), words.join(" "));
            match core.mel_checked(line.trim()) {
                Ok(v) => Some(v),
                Err(m) => {
                    core.push(format!("// Error: {m} //"), crate::core::LineKind::Error);
                    None
                }
            }
        }
        Value::String(_) | Value::Null => None,
        o => {
            core.run_callback(o, args);
            None
        }
    }
}

fn edit_tree(path: &str, items: Vec<Map<String, Value>>) {
    let _ = model_edit(path, &Map::from_iter([("__tree".to_string(), Value::Array(items.into_iter().map(Value::Object).collect()))]));
}

/// A treeView event from the shell: true when it was one, handled here.
pub fn ui_event(core: &mut Core, ev: &Value) -> bool {
    let Some(flag) = ev["fire"].as_array().and_then(|f| f.iter().filter_map(Value::as_str).find(|f| f.starts_with("__tree"))).map(str::to_string) else { return false };
    let path = ev["path"].as_str().unwrap_or("").to_string();
    if control_kind(&path).as_deref() != Some(TREE) {
        return false;
    }
    let args: Vec<Value> = ev["args"].as_array().cloned().unwrap_or_default();
    let mut items = items_of(&path);
    let cb = |k: &str| control_prop(&path, k).filter(|v| !v.is_null());
    match flag.as_str() {
        EV_SELECT => {
            let now: Vec<String> = args.iter().map(text).collect();
            let mut changed = false;
            let mut refused = false;
            for i in 0..items.len() {
                let n = name_of(&items[i]);
                let was = items[i].get("selected").is_some_and(truth);
                let is = now.contains(&n);
                if was == is {
                    continue;
                }
                if let Some(c) = cb("selectCommand") {
                    if call(core, &c, &[json!(n), json!(is as i32)]).is_some_and(|r| !r.is_null() && !truth(&r)) {
                        refused = true;
                        continue;
                    }
                }
                items[i].insert("selected".into(), json!(is));
                changed = true;
            }
            let shell_differs = refused;
            edit_tree(&path, items);
            if shell_differs {
                // The shell shows what was refused: send the tree back as it is.
                let all = items_of(&path);
                crate::scriptui::force_edit(&path, "__tree", Value::Array(all.into_iter().map(Value::Object).collect()));
            }
            if changed {
                if let Some(c) = cb("selectionChangedCommand") {
                    call(core, &c, &[]);
                }
            }
        }
        EV_EXPAND => {
            let (n, on) = (args.first().map(text).unwrap_or_default(), args.get(1).is_some_and(truth));
            if let Some(i) = find(&items, &n) {
                items[i].insert("expanded".into(), json!(on));
                edit_tree(&path, items);
                if let Some(c) = cb("expandCollapseCommand") {
                    call(core, &c, &[json!(n), json!(on as i32)]);
                }
            }
        }
        EV_DOUBLE => {
            let n = args.first().map(text).unwrap_or_default();
            if let Some(i) = find(&items, &n) {
                let label = items[i].get("label").map(text).unwrap_or_else(|| n.clone());
                if let Some(c) = cb("itemDblClickCommand") {
                    call(core, &c, &[json!(n)]);
                }
                if let Some(c) = cb("itemDblClickCommand2") {
                    call(core, &c, &[json!(n), json!(label)]);
                }
            }
        }
        EV_BUTTON => {
            let n = args.first().map(text).unwrap_or_default();
            let b = args.get(1).map(number).unwrap_or(1.0).max(1.0) as usize;
            let right = args.get(2).is_some_and(truth);
            let Some(i) = find(&items, &n) else { return true };
            let bt = button(&mut items[i], b);
            if !bt.get("enable").is_none_or(truth) {
                return true;
            }
            let style = bt.get("style").map(text).unwrap_or_default();
            let state = bt.get("state").map(text).unwrap_or_else(|| "buttonUp".into());
            let next = if right {
                state.clone()
            } else {
                match (style.as_str(), state.as_str()) {
                    ("2StateButton", "buttonUp") => "buttonDown".to_string(),
                    ("2StateButton", _) => "buttonUp".to_string(),
                    ("3StateButton", "buttonUp") => "buttonDown".to_string(),
                    ("3StateButton", "buttonDown") => "buttonThirdState".to_string(),
                    ("3StateButton", _) => "buttonUp".to_string(),
                    _ => state.clone(),
                }
            };
            bt.insert("state".into(), json!(next));
            let code = match next.as_str() {
                "buttonDown" => 1,
                "buttonThirdState" => 2,
                _ => 0,
            };
            edit_tree(&path, items);
            let key = if right { "__rightPressCommand" } else { "__pressCommand" };
            if let Some(c) = cb(key).and_then(|m| m.get(b.to_string()).cloned()) {
                call(core, &c, &[json!(n), json!(code)]);
            }
        }
        EV_EDIT => {
            let (old, typed) = (args.first().map(text).unwrap_or_default(), args.get(1).map(text).unwrap_or_default());
            let Some(i) = find(&items, &old) else { return true };
            let new_name = match cb("editLabelCommand") {
                Some(c) => call(core, &c, &[json!(old), json!(typed)]).map(|r| text(&r)).unwrap_or_default(),
                None => String::new(),
            };
            if new_name.is_empty() || new_name == old || find(&items, &new_name).is_some() {
                // Turned down: the label stays as it was.
                edit_tree(&path, items.clone());
                crate::scriptui::force_edit(&path, "__tree", Value::Array(items.into_iter().map(Value::Object).collect()));
                return true;
            }
            for it in items.iter_mut() {
                if parent_of(it) == old {
                    it.insert("parent".into(), json!(new_name));
                }
            }
            items[i].insert("name".into(), json!(new_name));
            items[i].remove("label");
            edit_tree(&path, items);
            if let Some(c) = cb("itemRenamedCommand") {
                call(core, &c, &[json!(old), json!(new_name)]);
            }
        }
        _ => {}
    }
    true
}
