//! Binary scene files (.mb) read through the .ma reader.

use aztek_geo::names;
use aztek_scene::{components, ma_file, mb_file, mesh_nodes::MeshNode, PlugRef, Session};
use serde_json::{json, Value};

fn data(name: &str) -> String {
    format!("{}/tests/data/mb/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn temp(name: &str) -> String {
    let dir = std::env::temp_dir().join(format!("aztek_mb_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name).to_str().unwrap().to_string()
}

fn point_count(s: &mut Session, shape: &str) -> i64 {
    run(s, "polyEvaluate", json!({"args": [shape], "vertex": true})).as_i64().unwrap_or(-1)
}

#[test]
fn a_mesh_scene_opens() {
    let mut s = Session::new();
    let w = ma_file::open_scene(&mut s, &data("gt-tools/dummy_mesh.mb")).unwrap();
    assert!(!w.iter().any(|x| x.contains("skipped")), "{w:?}");
    for name in ["Dummy_Mesh", "Dummy_MeshShape", "M_Dummy", "ramp_red_blue"] {
        assert!(s.graph.find(name).unwrap().is_some(), "{name}");
    }
    // The geometry is kept on the shape under its history.
    assert_eq!(point_count(&mut s, "Dummy_MeshShape"), 2240);
    let shape = s.graph.find("Dummy_MeshShape").unwrap().unwrap();
    assert_eq!(s.graph.parent(shape), s.graph.find("Dummy_Mesh").unwrap().unwrap());
    assert_eq!(run(&mut s, "nodeType", json!({"args": ["M_Dummy"]})), json!("standardSurface"));
    assert_eq!(run(&mut s, "file", json!({"query": true, "sceneName": true})), json!(data("gt-tools/dummy_mesh.mb")));
}

#[test]
fn values_on_nodes_the_file_did_not_make() {
    let mut s = Session::new();
    ma_file::open_scene(&mut s, &data("mayascenekit/file_owner_delete.mb")).unwrap();
    for name in ["deleteTex", "keepTex"] {
        assert_eq!(run(&mut s, "nodeType", json!({"args": [name]})), json!("file"));
    }
    let persp = run(&mut s, "getAttr", json!({"args": ["persp.translate"]}));
    assert_eq!(persp, json!([28.0, 21.0, 28.0]));
    // Rotations are kept in radians and shown in degrees.
    let r = run(&mut s, "getAttr", json!({"args": ["top.rotateX"]})).as_f64().unwrap();
    assert!((r + 90.0).abs() < 1e-9, "{r}");
}

#[test]
fn saved_again_as_ma_it_reads_the_same() {
    let mut s = Session::new();
    ma_file::open_scene(&mut s, &data("gt-tools/dummy_mesh.mb")).unwrap();
    let out = temp("dummy.ma");
    ma_file::save_scene(&mut s, &out, ma_file::Format::Ma).unwrap();
    let mut again = Session::new();
    ma_file::open_scene(&mut again, &out).unwrap();
    assert_eq!(point_count(&mut again, "Dummy_MeshShape"), 2240);
}

#[test]
fn import_and_type_flags() {
    let mut s = Session::new();
    run(&mut s, "file", json!({"args": [data("gt-tools/dummy_mesh.mb")], "import": true}));
    assert!(s.graph.find("Dummy_Mesh").unwrap().is_some());
    let mut t = Session::new();
    run(&mut t, "file", json!({"args": [data("gt-tools/dummy_mesh.mb")], "open": true, "force": true, "type": "mayaBinary"}));
    // A .mb name writes a binary file; -type mayaBinary gives a bare name the extension.
    run(&mut s, "file", json!({"args": [temp("out.mb")], "save": true}));
    assert!(mb_file::is_binary(&std::fs::read(temp("out.mb")).unwrap()));
    assert_eq!(run(&mut s, "file", json!({"query": true, "type": true})), json!(["mayaBinary"]));
    run(&mut s, "file", json!({"args": [temp("bare")], "save": true, "type": "mayaBinary"}));
    assert!(mb_file::is_binary(&std::fs::read(temp("bare.mb")).unwrap()));
    // Only the reference's two scene types.
    assert!(s.run("file", json!({"args": [temp("x")], "save": true, "type": "aztek"})).is_err());
}

/// The scene as .ma text, without the lines that name the file or the application.
fn scene_text(s: &mut Session, name: &str) -> String {
    let (text, _) = ma_file::write_text(s, name, None);
    text.lines().filter(|l| !l.starts_with("//") && !l.starts_with("fileInfo")).collect::<Vec<_>>().join("\n")
}

/// Lines that say the same: numbers equal to a binary file's single precision, where it keeps points that way.
fn same_line(a: &str, b: &str) -> bool {
    let (ta, tb): (Vec<&str>, Vec<&str>) = (a.split_whitespace().collect(), b.split_whitespace().collect());
    ta.len() == tb.len()
        && ta.iter().zip(&tb).all(|(x, y)| {
            let (x, y) = (x.trim_end_matches(';'), y.trim_end_matches(';'));
            match (x.parse::<f64>(), y.parse::<f64>()) {
                (Ok(p), Ok(q)) => (p - q).abs() <= 1e-6 * p.abs().max(q.abs()).max(1.0),
                _ => x == y,
            }
        })
}

fn first_difference(a: &str, b: &str) -> String {
    let (la, lb): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    for i in 0..la.len().max(lb.len()) {
        if !same_line(la.get(i).unwrap_or(&""), lb.get(i).unwrap_or(&"")) {
            return format!("line {i}:\n  ma: {:?}\n  mb: {:?}", la.get(i), lb.get(i));
        }
    }
    String::new()
}

fn saved_both_ways(s: &mut Session, name: &str) -> (String, String) {
    let (ma, mb) = (temp(&format!("{name}.ma")), temp(&format!("{name}.mb")));
    ma_file::save_scene(s, &ma, ma_file::Format::Ma).unwrap();
    let w = ma_file::save_scene(s, &mb, ma_file::Format::Mb).unwrap();
    assert!(w.is_empty(), "{w:?}");
    assert!(mb_file::is_binary(&std::fs::read(&mb).unwrap()));
    let mut from_ma = Session::new();
    ma_file::open_scene(&mut from_ma, &ma).unwrap();
    let mut from_mb = Session::new();
    let w = ma_file::open_scene(&mut from_mb, &mb).unwrap();
    assert!(w.is_empty(), "{w:?}");
    (scene_text(&mut from_ma, "x.ma"), scene_text(&mut from_mb, "x.ma"))
}

#[test]
fn written_as_binary_it_reads_as_the_ascii_file_does() {
    let mut s = Session::new();
    run(&mut s, "polyCube", json!({"name": "box"}));
    run(&mut s, "setKeyframe", json!({"args": ["box"], "attribute": "translateX", "time": 1, "value": 0}));
    run(&mut s, "setKeyframe", json!({"args": ["box"], "attribute": "translateX", "time": 10, "value": 5}));
    run(&mut s, "setKeyframe", json!({"args": ["box"], "attribute": "rotateY", "time": 5, "value": 45}));
    run(&mut s, "addAttr", json!({"args": ["box"], "longName": "blend", "attributeType": "double", "minValue": 0, "maxValue": 1, "defaultValue": 0.5, "keyable": true}));
    run(&mut s, "addAttr", json!({"args": ["box"], "longName": "note", "dataType": "string"}));
    run(&mut s, "setAttr", json!({"args": ["box.note", "hello"], "type": "string"}));
    run(&mut s, "addAttr", json!({"args": ["box"], "longName": "mode", "attributeType": "enum", "enumName": "a:b:c"}));
    run(&mut s, "select", json!({"clear": true}));
    run(&mut s, "joint", json!({"position": [0, 0, 0], "name": "j1"}));
    run(&mut s, "joint", json!({"position": [0, 2, 0], "name": "j2"}));
    run(&mut s, "select", json!({"clear": true}));
    run(&mut s, "polySphere", json!({"name": "ball"}));
    run(&mut s, "skinCluster", json!({"args": ["j1", "j2", "ball"]}));
    run(&mut s, "circle", json!({"name": "ring"}));
    run(&mut s, "parentConstraint", json!({"args": ["box", "ring"]}));
    run(&mut s, "setAttr", json!({"args": ["ring.visibility", false]}));
    run(&mut s, "setAttr", json!({"args": ["box.translateY"], "lock": true}));
    run(&mut s, "currentTime", json!({"args": [7]}));
    let (ma, mb) = saved_both_ways(&mut s, "rich");
    let d = first_difference(&ma, &mb);
    assert!(d.is_empty(), "{d}");
}

#[test]
fn a_reference_binary_file_written_again_reads_the_same() {
    let mut s = Session::new();
    ma_file::open_scene(&mut s, &data("gt-tools/dummy_mesh.mb")).unwrap();
    let (ma, mb) = saved_both_ways(&mut s, "dummy_again");
    let d = first_difference(&ma, &mb);
    assert!(d.is_empty(), "{d}");
}

#[test]
fn not_a_scene() {
    assert!(mb_file::convert(b"FOR4\0\0\0\x04ABCD").is_err());
    let path = temp("bad.mb");
    std::fs::write(&path, "createNode transform;").unwrap();
    let mut s = Session::new();
    assert!(ma_file::open_scene(&mut s, &path).is_err());
}

fn legacy_leaf(tag: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut out = tag.to_vec();
    out.extend((data.len() as u32).to_be_bytes());
    out.extend_from_slice(data);
    while out.len() % 4 != 0 {
        out.push(0);
    }
    out
}

fn legacy_group(form: &[u8; 4], children: &[Vec<u8>]) -> Vec<u8> {
    let mut body = form.to_vec();
    for c in children {
        body.extend_from_slice(c);
    }
    let mut out = b"FOR4".to_vec();
    out.extend((body.len() as u32).to_be_bytes());
    out.extend_from_slice(&body);
    while out.len() % 4 != 0 {
        out.push(0);
    }
    out
}

fn legacy_node(form: &[u8; 4], flags: u8, name: &str, parent: Option<&str>, kids: Vec<Vec<u8>>) -> Vec<u8> {
    let mut crea = vec![flags];
    crea.extend_from_slice(name.as_bytes());
    crea.push(0);
    if let Some(p) = parent {
        crea.extend_from_slice(p.as_bytes());
        crea.push(0);
    }
    let mut children = vec![legacy_leaf(b"CREA", &crea)];
    children.extend(kids);
    legacy_group(form, &children)
}

fn legacy_mesh_leaf(points: &[[f32; 3]], edges: &[(u32, u32, bool)], faces: &[&[i64]], normals: &[[f32; 3]]) -> Vec<u8> {
    let mut d = Vec::new();
    d.extend_from_slice(b"o\0");
    d.push(0x20);
    d.extend(((points.len() * 3) as u32).to_be_bytes());
    for p in points {
        for v in p {
            d.extend(v.to_be_bytes());
        }
    }
    d.extend(((edges.len() * 2) as u32).to_be_bytes());
    for &(a, b, hard) in edges {
        d.extend((a | if hard { 0x8000_0000 } else { 0 }).to_be_bytes());
        d.extend(b.to_be_bytes());
    }
    let words: usize = faces.iter().map(|f| f.len()).sum();
    d.extend((words as u32).to_be_bytes());
    for (fi, face) in faces.iter().enumerate() {
        for (k, &e) in face.iter().enumerate() {
            let mut w = if e < 0 { ((!e) as u32) | 0x8000_0000 } else { e as u32 };
            if k + 1 == face.len() {
                w |= 0x4000_0000;
                if fi + 1 == faces.len() {
                    w |= 0x2000_0000;
                }
            }
            d.extend(w.to_be_bytes());
        }
    }
    d.extend(((normals.len() * 3) as u32).to_be_bytes());
    for n in normals {
        for v in n {
            d.extend(v.to_be_bytes());
        }
    }
    if !normals.is_empty() {
        d.extend(0u32.to_be_bytes());
    }
    d.extend(0u32.to_be_bytes());
    d.extend(0u32.to_be_bytes());
    legacy_leaf(b"MESH", &d)
}

fn reference_root_form() -> [u8; 4] {
    let bytes = std::fs::read(data("gt-tools/dummy_mesh.mb")).unwrap();
    bytes[16..20].try_into().unwrap()
}

fn legacy_scene() -> Vec<u8> {
    let points = [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
    let edges = [(0, 1, true), (1, 2, true), (2, 3, true), (3, 0, true)];
    let faces: &[&[i64]] = &[&[0, 1, 2, 3]];
    let normals = [[0.0f32, 0.0, 1.0], [0.5, 0.0, 0.8660254], [0.0, 0.5, 0.8660254], [-0.5, 0.0, 0.8660254]];
    let head = legacy_group(b"HEAD", &[legacy_leaf(b"VERS", b"8.0\0")]);
    let rig = legacy_node(b"XFRM", 0x0c, "Rig", None, Vec::new());
    let unit = legacy_node(b"XFRM", 0x0c, "Unit", Some("Rig"), Vec::new());
    let shape = legacy_node(b"DMSH", 0x04, "UnitShape", Some("Unit"), vec![legacy_mesh_leaf(&points, &edges, faces, &normals)]);
    legacy_group(&reference_root_form(), &[head, rig, unit, shape])
}

fn check_legacy_scene(s: &mut Session) {
    let rig = s.graph.find("Rig").unwrap().unwrap();
    let unit = s.graph.find("Unit").unwrap().unwrap();
    let shape = s.graph.find("UnitShape").unwrap().unwrap();
    assert_eq!(s.graph.parent(unit), rig);
    assert_eq!(s.graph.parent(shape), unit);
    s.graph.evaluate();
    let shape = components::as_mesh(&s.graph, shape).unwrap();
    let m = s.graph.value(&PlugRef::new(shape, MeshNode::OUT_MESH as i32)).unwrap().as_mesh().unwrap().clone();
    let stored = m.corner_attrs().get::<[f32; 3]>(names::NORMAL);
    let want = [[0.0, 0.0, 1.0], [0.5, 0.0, 0.8660254], [0.0, 0.5, 0.8660254], [-0.5, 0.0, 0.8660254]];
    assert_eq!(stored.len(), 4);
    for c in m.face_corners(0) {
        let p = m.corner_point(c) as usize;
        assert_eq!(stored[c as usize], want[p], "{stored:?}");
    }
}

fn legacy_value(tag: &[u8; 4], attr: &str, raw: &[u8]) -> Vec<u8> {
    let mut d = attr.as_bytes().to_vec();
    d.push(0);
    d.push(0x20);
    d.extend_from_slice(raw);
    legacy_leaf(tag, &d)
}

/// A transform whose visibility is driven by a legacy 8.0 curve with one key at frame 1, value 1. Old binary key
/// times are 32-bit ticks at 6000 a second; reading them as 64-bit ticks drops the key and hides the transform.
fn legacy_visibility_scene() -> Vec<u8> {
    let head = legacy_group(b"HEAD", &[legacy_leaf(b"VERS", b"8.0\0")]);
    let panel = legacy_node(b"XFRM", 0x0c, "Panel", None, Vec::new());
    let mut key = Vec::new();
    key.extend_from_slice(&250u32.to_be_bytes()); // frame 1 at 24 fps, 6000 ticks a second
    key.extend_from_slice(&1.0f64.to_be_bytes());
    let curve = legacy_node(
        b"PCTU",
        0x0c,
        "Panel_visibility",
        None,
        vec![
            legacy_value(b"DBLE", "tan", &9.0f64.to_be_bytes()),
            legacy_value(b"DBLE", "wgt", &0.0f64.to_be_bytes()),
            legacy_value(b"CMPD", "ktv[0]", &key),
        ],
    );
    let mut conn = vec![0u8];
    conn.extend_from_slice(b"Panel_visibility.o\0");
    conn.extend_from_slice(b"Panel.v\0");
    let connections = legacy_group(b"CONS", &[legacy_leaf(b"CWFL", &conn)]);
    legacy_group(&reference_root_form(), &[head, panel, curve, connections])
}

#[test]
fn legacy_binary_animation_curves_keep_their_keys() {
    let path = temp("legacy_visibility.mb");
    std::fs::write(&path, legacy_visibility_scene()).unwrap();
    for (open, mut s) in [("open", Session::new()), ("import", Session::new())] {
        if open == "open" {
            let w = ma_file::open_scene(&mut s, &path).unwrap();
            assert!(w.is_empty(), "{w:?}");
        } else {
            run(&mut s, "file", json!({"args": [path], "import": true}));
        }
        assert_eq!(run(&mut s, "keyframe", json!({"args": ["Panel_visibility"], "query": true, "queried": ["keyframeCount"]})), json!(1), "{open}");
        assert_eq!(run(&mut s, "keyframe", json!({"args": ["Panel_visibility"], "query": true, "queried": ["timeChange"]})), json!([1.0]), "{open}");
        assert_eq!(run(&mut s, "getAttr", json!({"args": ["Panel.visibility"]})), json!(true), "{open}");
        run(&mut s, "currentTime", json!({"args": [40.0]}));
        assert_eq!(run(&mut s, "getAttr", json!({"args": ["Panel.visibility"]})), json!(true), "{open} at frame 40");
    }
}

#[test]
fn legacy_binary_keeps_short_parents_and_corner_normals_on_open_and_import() {
    let path = temp("legacy_asset.mb");
    std::fs::write(&path, legacy_scene()).unwrap();
    let mut opened = Session::new();
    let w = ma_file::open_scene(&mut opened, &path).unwrap();
    assert!(w.is_empty(), "{w:?}");
    check_legacy_scene(&mut opened);

    // The tools window brings a character in with an import rather than an open.
    let mut imported = Session::new();
    run(&mut imported, "file", json!({"args": [path], "import": true}));
    check_legacy_scene(&mut imported);

    let (ma, mb) = saved_both_ways(&mut opened, "legacy_asset_round_trip");
    let d = first_difference(&ma, &mb);
    assert!(d.is_empty(), "{d}");
    let mb_path = temp("legacy_asset_round_trip_again.mb");
    ma_file::save_scene(&mut opened, &mb_path, ma_file::Format::Mb).unwrap();
    let mut reopened = Session::new();
    ma_file::open_scene(&mut reopened, &mb_path).unwrap();
    check_legacy_scene(&mut reopened);
}

fn reals(out: &mut Vec<u8>, v: &[f64]) {
    v.iter().for_each(|x| out.extend(x.to_be_bytes()));
}

fn words(out: &mut Vec<u8>, v: &[u32]) {
    v.iter().for_each(|x| out.extend(x.to_be_bytes()));
}

/// A surface's stored value: 3 spans round by 1 along, closed the way a mouth's surface is (#2117).
fn surface_value() -> (Vec<u8>, Vec<[f64; 3]>) {
    let cvs: Vec<[f64; 3]> = (0..2).flat_map(|u| (0..4).map(move |v| [u as f64, v as f64, (u * v) as f64 * 0.5])).collect();
    let mut d = Vec::new();
    words(&mut d, &[1, 1, 1, 3, 0, 0]);
    d.push(0);
    words(&mut d, &[3, 2]);
    reals(&mut d, &[0.0, 1.0]);
    words(&mut d, &[4]);
    reals(&mut d, &[0.0, 1.0, 2.0, 3.0]);
    words(&mut d, &[8]);
    cvs.iter().for_each(|p| reals(&mut d, p));
    d.push(b'N');
    (d, cvs)
}

fn one_surface(value: &[u8]) -> Vec<u8> {
    let head = legacy_group(b"HEAD", &[legacy_leaf(b"VERS", b"8.0\0")]);
    let lips = legacy_node(b"XFRM", 0x0c, "lips", None, Vec::new());
    let shape = legacy_node(b"NSRF", 0x04, "lipsShape", Some("lips"), vec![legacy_value(b"NRBS", "cc", value)]);
    legacy_group(&reference_root_form(), &[head, lips, shape])
}

#[test]
fn a_surfaces_stored_value_is_read() {
    let (value, cvs) = surface_value();
    let path = temp("surface.mb");
    std::fs::write(&path, one_surface(&value)).unwrap();
    let mut s = Session::new();
    let w = ma_file::open_scene(&mut s, &path).unwrap();
    assert!(w.is_empty(), "{w:?}");
    for (i, want) in cvs.iter().enumerate() {
        let at = format!("lips.cv[{}][{}]", i / 4, i % 4);
        assert_eq!(run(&mut s, "xform", json!({"args": [at], "query": true, "translation": true})), json!(want));
    }
    // Cut short anywhere, or with more after it than a surface with no trims has: left out, and said so.
    for bad in [value[..value.len() - 9].to_vec(), value[..40].to_vec(), [value.clone(), vec![0; 8]].concat()] {
        std::fs::write(&path, one_surface(&bad)).unwrap();
        let w = ma_file::open_scene(&mut Session::new(), &path).unwrap();
        assert!(w.iter().any(|x| x.contains("NRBS")), "{w:?}");
    }
}

/// A surface and a lattice's moved points, saved as binary, read as they do from the text (#2117).
#[test]
fn surfaces_and_lattices_go_through_a_binary_file() {
    let mut s = Session::new();
    run(&mut s, "sphere", json!({"name": "eye"}));
    run(&mut s, "polySphere", json!({"name": "ball"}));
    run(&mut s, "lattice", json!({"args": ["ball"], "divisions": [2, 3, 4], "objectCentered": true, "name": "ffd"}));
    run(&mut s, "delete", json!({"args": ["eye"], "constructionHistory": true}));
    let (ma, mb) = saved_both_ways(&mut s, "surfaces");
    assert!(ma.contains("-type \"nurbsSurface\"") && ma.contains("-type \"lattice\" 2 3 4 24"), "{ma}");
    let d = first_difference(&ma, &mb);
    assert!(d.is_empty(), "{d}");
}
