//! transferShadingSets: faces of the target meshes take the shading group of the nearest source face.

use aztek_scene::Session;
use serde_json::{json, Value};

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn scene() -> Session {
    let mut s = Session::new();
    aztek_scene::cameras::make_defaults(&mut s.graph);
    run(&mut s, "polyCube", json!({"name": "src"}));
    run(&mut s, "polyCube", json!({"name": "tgt"}));
    run(&mut s, "shadingNode", json!({"args": ["lambert"], "asShader": true, "name": "redMat"}));
    run(&mut s, "sets", json!({"renderable": true, "noSurfaceShader": true, "empty": true, "name": "redSG"}));
    run(&mut s, "connectAttr", json!({"args": ["redMat.outColor", "redSG.surfaceShader"]}));
    s
}

fn red(s: &mut Session, face: &str) -> bool {
    run(s, "sets", json!({"isMember": "redSG", "args": [face]})) == json!(true)
}

#[test]
fn faces_take_the_nearest_source_faces_group() {
    for method in [0, 1] {
        let mut s = scene();
        run(&mut s, "sets", json!({"edit": true, "forceElement": "redSG", "args": ["src.f[0:2]"]}));
        run(&mut s, "transferShadingSets", json!({"args": ["src", "tgt"], "searchMethod": method}));
        for f in 0..6 {
            assert_eq!(red(&mut s, &format!("tgt.f[{f}]")), f <= 2, "method {method}, face {f}");
        }
        assert_eq!(run(&mut s, "sets", json!({"isMember": "initialShadingGroup", "args": ["tgt.f[4]"]})), json!(true));
    }
}

#[test]
fn one_group_shades_the_whole_target() {
    let mut s = scene();
    run(&mut s, "sets", json!({"edit": true, "forceElement": "redSG", "args": ["src"]}));
    run(&mut s, "select", json!({"args": ["src", "tgt"]}));
    run(&mut s, "transferShadingSets", json!({}));
    let members = run(&mut s, "sets", json!({"args": ["redSG"], "query": true}));
    assert!(members.as_array().unwrap().iter().any(|m| m == "tgtShape" || m == "tgt"), "{members}");
}

#[test]
fn world_or_object_space() {
    for (space, far_side_red) in [(1, false), (0, true)] {
        let mut s = scene();
        run(&mut s, "sets", json!({"edit": true, "forceElement": "redSG", "args": ["src.f[4]"]}));
        run(&mut s, "move", json!({"args": ["tgt"], "absolute": true, "by": [10.0, 0.0, 0.0]}));
        run(&mut s, "transferShadingSets", json!({"args": ["src", "tgt"], "sampleSpace": space, "searchMethod": 1}));
        // The target's -x face faces the source's +x face from across the gap.
        assert_eq!(red(&mut s, "tgt.f[5]"), far_side_red, "space {space}");
        assert!(red(&mut s, "tgt.f[4]"), "space {space}");
    }
}

#[test]
fn settings_edit_and_query() {
    let mut s = scene();
    assert_eq!(run(&mut s, "transferShadingSets", json!({"query": true, "queried": ["sampleSpace"]})), json!(0));
    run(&mut s, "transferShadingSets", json!({"edit": true, "sampleSpace": 1, "searchMethod": 1}));
    assert_eq!(run(&mut s, "transferShadingSets", json!({"query": true, "queried": ["sampleSpace"]})), json!(1));
    assert_eq!(run(&mut s, "transferShadingSets", json!({"query": true, "queried": ["searchMethod"]})), json!(1));
    assert!(s.run("transferShadingSets", json!({"args": ["src"]})).is_err());
    assert!(s.run("transferShadingSets", json!({"args": ["src", "tgt"], "sampleSpace": 4})).is_err());
}
