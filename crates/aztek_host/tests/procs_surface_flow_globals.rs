//! The Surface Flow creator, its pieces, queries and removal.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn string(c: &mut Core, src: &str) -> String {
    let v = ok(c, src);
    v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string())
}

fn setup(c: &mut Core) {
    ok(c, "source includeSurfaceFlowGlobals;");
    ok(c, "includeSurfaceFlowGlobals();");
    ok(c, "nurbsPlane -name sfSurfaceA -width 4; nurbsPlane -name sfSurfaceB -width 4;");
}

fn flow(c: &mut Core, name: &str, surface: &str) -> String {
    string(c, &format!(
        "main_flowAlongSurface(\"{name}\", \"{surface}\", \"\", 1, 2.0, \"particle\", 20, 0, 2, 1.0, 3.0, 0.0, 1.0);"
    ))
}

#[test]
fn a_flow_is_built_and_queried() {
    let mut c = Core::new();
    setup(&mut c);
    assert_eq!(ok(&mut c, "optionVar -q surfaceFlow_controlResolution;"), json!(20));
    assert_eq!(ok(&mut c, "optionVar -q surfaceFlow_maxAgeRatio;"), json!(1.0));

    let made = flow(&mut c, "sfFlow", "sfSurfaceA");
    assert!(!made.is_empty());
    assert_eq!(ok(&mut c, &format!("main_isSurfaceFlow(\"{made}\");")), json!(1));
    assert_eq!(string(&mut c, &format!("surfaceFlowTag(\"{made}\");")), "surfaceFlow");
    assert_eq!(string(&mut c, "surfaceFlowTag(\"sfSurfaceA\");"), "surface");
    assert_eq!(string(&mut c, &format!("main_surfaceFlowReferenceSurface(\"{made}\");")), "sfSurfaceAShape");
    assert_eq!(string(&mut c, &format!("main_surfaceFlowActualSurface(\"{made}\");")), "sfSurfaceAShape");
    assert_eq!(string(&mut c, &format!("main_surfaceFlowActualSurface(\"sfSurfaceA\");")), "sfSurfaceAShape");

    assert!(!string(&mut c, &format!("main_surfaceFlowEmitter(\"{made}\");")).is_empty());
    assert!(!string(&mut c, &format!("main_surfaceFlowGoal(\"{made}\");")).is_empty());
    assert_eq!(ok(&mut c, &format!("size(main_surfaceFlowEdgeCurves(\"{made}\"));")), json!(4));
    assert_eq!(ok(&mut c, &format!("size(main_surfaceFlowMinCurves(\"{made}\"));")), json!(2));
    assert_eq!(ok(&mut c, &format!("size(main_surfaceFlowMaxCurves(\"{made}\"));")), json!(2));
    assert_eq!(ok(&mut c, &format!("size(main_surfaceFlowLofts(\"{made}\"));")), json!(1));
    assert_eq!(ok(&mut c, &format!("size(main_surfaceFlowRamps(\"{made}\"));")), json!(1));
    assert!(ok(&mut c, &format!("size(main_surfaceFlowResolutionPlanes(\"{made}\"));")).as_i64().unwrap() >= 1);
    assert_eq!(ok(&mut c, &format!("size(main_surfaceFlowManips(\"{made}\"));")), json!(2));

    let particles = ok(&mut c, &format!("main_surfaceFlowParticles(\"{made}\");"));
    let particle = particles.as_array().unwrap()[0].as_str().unwrap().to_string();
    assert_eq!(ok(&mut c, &format!("main_isParticleInSurfaceFlow(\"{made}\", \"{particle}\");")), json!(1));
    let drivers = ok(&mut c, &format!("main_surfaceFlowsDrivingParticle(\"{particle}\");"));
    assert!(drivers.as_array().unwrap().iter().any(|v| v == &json!(made)), "{drivers}");

    ok(&mut c, &format!("select -replace \"{made}\";"));
    assert_eq!(ok(&mut c, "size(main_selectedSurfaceFlows());"), json!(1));
    assert!(ok(&mut c, "size(main_selectedSurfaceFlowsAndSurfaces());").as_i64().unwrap() >= 1);
    ok(&mut c, "errorNotFlowObject(\"sfSurfaceA\");");
}

#[test]
fn several_surfaces_share_or_own_particles() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "select -replace sfSurfaceA sfSurfaceB;");
    let flows = ok(&mut c, "main_flowAlongSurfaces(\"sfMulti\", 1, 1.5, 1, \"particle\", 20, 0, 2, 1.0, 1.0, 0.0, 1.0);");
    assert_eq!(flows.as_array().unwrap().len(), 2, "{flows}");

    ok(&mut c, "select -replace sfSurfaceA sfSurfaceB;");
    let shared = ok(&mut c, "main_flowAlongSurfaces(\"sfShared\", 1, 1.5, 0, \"particle\", 20, 0, 2, 1.0, 1.0, 0.0, 1.0);");
    let shared_flows = shared.as_array().unwrap();
    assert_eq!(shared_flows.len(), 2);
    let first_particles = ok(&mut c, &format!("main_surfaceFlowParticles(\"{}\");", shared_flows[0].as_str().unwrap()));
    let second_particles = ok(&mut c, &format!("main_surfaceFlowParticles(\"{}\");", shared_flows[1].as_str().unwrap()));
    assert_eq!(first_particles, second_particles);
}

#[test]
fn particles_and_flows_are_removed() {
    let mut c = Core::new();
    setup(&mut c);
    let made = flow(&mut c, "sfDelete", "sfSurfaceA");
    let particles = ok(&mut c, &format!("main_surfaceFlowParticles(\"{made}\");"));
    let particle = particles.as_array().unwrap()[0].as_str().unwrap().to_string();

    ok(&mut c, &format!("main_removeParticleFromSurfaceFlow(\"{made}\", \"{particle}\");"));
    assert_eq!(ok(&mut c, &format!("size(main_surfaceFlowParticles(\"{made}\"));")), json!(0));

    ok(&mut c, &format!("main_deleteSurfaceFlow(\"{made}\", 0);"));
    assert_eq!(ok(&mut c, &format!("main_isSurfaceFlow(\"{made}\");")), json!(0));

    let second = flow(&mut c, "sfDelete2", "sfSurfaceB");
    ok(&mut c, &format!("select -replace \"{second}\";"));
    ok(&mut c, "main_removeParticlesFromSurfaceFlow(main_selectedSurfaceFlows()[0]);");
    ok(&mut c, "main_deleteSurfaceFlows(0, 1);");

    let third = flow(&mut c, "sfDelete3", "sfSurfaceA");
    ok(&mut c, &format!("select -replace \"{third}\";"));
    ok(&mut c, "main_deleteSurfaceFlows(1, 1);");
    assert_eq!(ok(&mut c, &format!("main_isSurfaceFlow(\"{third}\");")), json!(0));
}

#[test]
fn defaults_and_invalid_objects() {
    let mut c = Core::new();
    setup(&mut c);
    assert_eq!(ok(&mut c, "surfaceFlowTag(\"doesNotExist\");"), json!(""));
    assert_eq!(ok(&mut c, "main_isSurfaceFlow(\"doesNotExist\");"), json!(0));
    assert_eq!(ok(&mut c, "main_isParticleInSurfaceFlow(\"doesNotExist\", \"p\");"), json!(0));
    ok(&mut c, "main_flowAlongSurface(\"bad\", \"doesNotExist\", \"\", 0, 1, \"particle\", 1, 0, 1, 1, 1, 0, 1);");
    ok(&mut c, "main_removeParticleFromSurfaceFlow(\"doesNotExist\", \"p\"); main_removeParticlesFromSurfaceFlow(\"doesNotExist\");");
    ok(&mut c, "main_deleteSurfaceFlow(\"doesNotExist\", 1);");
    ok(&mut c, "includeSurfaceFlowGlobals();");
    assert_eq!(ok(&mut c, "optionVar -q surfaceFlow_type;"), json!("particle"));
}
