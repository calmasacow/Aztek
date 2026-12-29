//! Create > Type and Create > SVG: meshes that follow their text, font and file.
use aztek_scene::Session;
use serde_json::{json, Value};

fn run(s: &mut Session, c: &str, a: Value) -> Value {
    s.run(c, a.clone()).unwrap_or_else(|e| panic!("{c} {a}: {e}"))
}

fn count(s: &mut Session, n: &str, what: &str) -> i64 {
    let v = run(s, "polyEvaluate", json!({"args": [n], what: true}));
    v.as_i64().or_else(|| v[0].as_i64()).unwrap_or_else(|| panic!("{v}"))
}

/// [min, max] on an axis.
fn span(s: &mut Session, n: &str, axis: usize) -> [f64; 2] {
    let b = run(s, "exactWorldBoundingBox", json!({"args": [n]}));
    [b[axis].as_f64().unwrap(), b[axis + 3].as_f64().unwrap()]
}

/// In Aztek's own font, so the shapes are the same on every machine.
fn letters(s: &mut Session, text: &str) -> [String; 3] {
    let v = run(s, "aztekType", json!({"text": text, "font": "DejaVu Sans", "style": "Book"}));
    [0, 1, 2].map(|k| v[k].as_str().unwrap().to_string())
}

#[test]
fn the_mesh_follows_the_text() {
    let mut s = Session::new();
    let [mesh, node, extrude] = letters(&mut s, "O");
    assert_eq!((mesh.as_str(), node.as_str(), extrude.as_str()), ("typeMesh1", "type1", "typeExtrude1"));
    assert_eq!(count(&mut s, &mesh, "shell"), 1);
    // One hole through it: a ring.
    assert_eq!(count(&mut s, &mesh, "vertex") - count(&mut s, &mesh, "edge") + count(&mut s, &mesh, "face"), 0);
    assert_eq!(span(&mut s, &mesh, 2), [0.0, 1.8]);
    let one = span(&mut s, &mesh, 0);
    run(&mut s, "aztekType", json!({"edit": true, "text": "OiO"}));
    assert_eq!(count(&mut s, &mesh, "shell"), 4);
    let three = span(&mut s, &mesh, 0);
    assert!(three[1] > one[1] * 2.0, "{one:?} {three:?}");
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["type1.textInput"]})), json!("4F 69 4F"));
    // Through setAttr too, and back with undo.
    run(&mut s, "setAttr", json!({"args": ["type1.fontSize", 20.0]}));
    let big = span(&mut s, &mesh, 0);
    assert!((big[1] - 2.0 * three[1]).abs() < 1e-3, "{big:?}");
    run(&mut s, "setAttr", json!({"args": ["typeExtrude1.extrudeDistance", 5.0]}));
    assert_eq!(span(&mut s, &mesh, 2), [0.0, 5.0]);
    run(&mut s, "undo", json!({}));
    run(&mut s, "undo", json!({}));
    run(&mut s, "undo", json!({}));
    assert_eq!(count(&mut s, &mesh, "shell"), 1);
}

#[test]
fn lines_and_alignment() {
    let mut s = Session::new();
    let [mesh, ..] = letters(&mut s, "HH\nH");
    let left = span(&mut s, &mesh, 0);
    let down = span(&mut s, &mesh, 1);
    assert!(left[0] >= 0.0 && down[0] < -10.0 && down[1] > 7.0, "{left:?} {down:?}");
    run(&mut s, "aztekType", json!({"edit": true, "alignment": "right"}));
    assert!(span(&mut s, &mesh, 0)[1] <= 0.0);
    run(&mut s, "aztekType", json!({"edit": true, "alignment": "center"}));
    let mid = span(&mut s, &mesh, 0);
    assert!((mid[0] + mid[1]).abs() < 0.2, "{mid:?}");
    let q = run(&mut s, "aztekType", json!({"query": true}));
    assert_eq!((&q["text"], &q["alignment"], &q["font"]), (&json!("HH\nH"), &json!("center"), &json!("DejaVu Sans")));
    assert!(run(&mut s, "aztekType", json!({"query": true, "fonts": true})).as_array().unwrap().contains(&json!("DejaVu Sans")));
    assert!(!run(&mut s, "aztekType", json!({"query": true, "styles": true, "font": "DejaVu Sans"})).as_array().unwrap().is_empty());
}

#[test]
fn saved_and_opened_it_is_still_live() {
    let mut s = Session::new();
    letters(&mut s, "Aé");
    let path = std::env::temp_dir().join(format!("aztek_type_{}.ma", std::process::id()));
    run(&mut s, "file", json!({"rename": path.to_string_lossy()}));
    run(&mut s, "file", json!({"save": true, "type": "mayaAscii"}));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("requires") && text.contains("\"Type\""), "no requires line for the plug-in");
    let mut t = Session::new();
    run(&mut t, "file", json!({"args": [path.to_string_lossy()], "open": true, "force": true}));
    let _ = std::fs::remove_file(path);
    assert_eq!(run(&mut t, "aztekType", json!({"args": ["typeMesh1"], "query": true}))["text"], json!("Aé"));
    let before = count(&mut t, "typeMesh1", "shell");
    assert_eq!(before, 3);
    run(&mut t, "aztekType", json!({"args": ["typeMesh1"], "edit": true, "text": "I"}));
    assert_eq!(count(&mut t, "typeMesh1", "shell"), 1);
}

#[test]
fn an_svg_follows_its_file() {
    let path = std::env::temp_dir().join(format!("aztek_svg_{}.svg", std::process::id()));
    let write = |body: &str| std::fs::write(&path, format!("<svg xmlns=\"http://www.w3.org/2000/svg\">{body}</svg>")).unwrap();
    // A frame, a circle over its edge joined to it, and lines with no fill.
    write(r##"<g transform="translate(100 50) scale(2)"><path fill-rule="evenodd" d="M0,0h40v20h-40zM5,5v10h30v-10z"/><circle cx="40" cy="10" r="4"/></g><rect width="900" height="900" style="fill:none"/>"##);
    let mut s = Session::new();
    let v = run(&mut s, "aztekType", json!({"svg": path.to_string_lossy()}));
    assert_eq!(v, json!(["svgMesh1", "svgToPoly1", "typeExtrude1"]));
    assert_eq!(count(&mut s, "svgMesh1", "shell"), 1);
    let (x, y) = (span(&mut s, "svgMesh1", 0), span(&mut s, "svgMesh1", 1));
    assert!((x[0] + 5.0).abs() < 1e-3 && (x[1] - 5.0).abs() < 1e-3, "{x:?}");
    assert!((y[1] - y[0] - 10.0 * 20.0 / 44.0).abs() < 1e-3, "{y:?}");
    // The file changed: naming it again reads it again.
    write(r##"<rect width="10" height="10" rx="2"/><rect x="20" width="10" height="10"/><ellipse cx="60" cy="5" rx="9" ry="4"/>"##);
    run(&mut s, "aztekType", json!({"edit": true, "svg": path.to_string_lossy()}));
    assert_eq!(count(&mut s, "svgMesh1", "shell"), 3);
    let _ = std::fs::remove_file(&path);
    assert!(s.run("aztekType", json!({"svg": path.to_string_lossy()})).is_err());
}

#[test]
fn every_letter_is_closed_and_whole() {
    let mut s = Session::new();
    let [mesh, ..] = letters(&mut s, "a");
    let fonts: Vec<String> = ["DejaVu Sans", "Liberation Sans", "Arial"].map(String::from).to_vec();
    for font in fonts {
        run(&mut s, "aztekType", json!({"args": [mesh], "edit": true, "font": font}));
        for c in ('!'..='~').chain("ÀßØçñ&§".chars()) {
            run(&mut s, "aztekType", json!({"args": [mesh], "edit": true, "text": c.to_string()}));
            let (v, e, f) = (count(&mut s, &mesh, "vertex"), count(&mut s, &mesh, "edge"), count(&mut s, &mesh, "face"));
            // The caps' triangles and the sides' quads use each edge twice.
            assert_eq!(2 * e, 3 * (f - v / 2) + 4 * (v / 2), "{c} in {font} is open");
            let islands = match c {
                'i' | 'j' | '!' | '?' | ':' | ';' | '=' | 'ñ' | 'À' => Some(2),
                '"' | '%' => None,
                _ => Some(1),
            };
            if let Some(n) = islands {
                assert_eq!(count(&mut s, &mesh, "shell"), n, "{c} in {font}");
            }
        }
    }
}
