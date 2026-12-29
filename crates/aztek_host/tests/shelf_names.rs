//! The names the default shelves run, and the hair, cloth and cache items behind them, run from MEL with no window.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, code: &str) -> Value {
    c.mel_checked(code).unwrap_or_else(|e| panic!("{code}\n{e}"))
}

fn num(c: &mut Core, code: &str) -> f64 {
    let v = ok(c, code);
    v.as_f64().or_else(|| v.as_bool().map(f64::from)).unwrap_or_else(|| panic!("{code}: {v}"))
}

/// What to have in the scene and selected, then the name to run, then an expression that must be true.
const CASES: &[(&str, &str, &str)] = &[
    ("", "CreatePolygonSphere", "size(`ls -type polySphere`) == 1"),
    ("", "CreatePolygonPlatonic", "size(`ls -type mesh`) == 1"),
    ("", "CreatePolygonSuperEllipse", "size(`ls -type mesh`) == 1"),
    ("polyCube -n a; polyCube -n b; move 0.5 0.5 0.5 b; select a b;", "PolygonBooleanDifference", "size(`ls -type polyCBoolOp`) == 1"),
    ("polyCube -n a; polyCube -n b; select a b;", "CombinePolygons", "size(`ls -type polyUnite`) == 1"),
    ("polyCube -n a; select a.f[0];", "ExtractFace", "size(`ls -type mesh -ni`) >= 1"),
    ("polyCube -n a; select a;", "SmoothPolygon", "`polyEvaluate -f a` > 6"),
    ("polySphere -n a; select a;", "ReducePolygon", "`polyEvaluate -f a` < 400"),
    ("polyCube -n a; select a.f[0];", "DuplicateFace", "`polyEvaluate -f a` >= 6"),
    ("polyCube -n a; select a.e[0];", "PolygonCollapse", "`polyEvaluate -v a` == 7"),
    ("polyCube -n a; select a.vtx[0:1];", "MergeToCenter", "`polyEvaluate -v a` == 7"),
    ("polyPlane -n a -sx 4 -sy 4; select a.f[5:6] a.f[9:10];", "PolyCircularize", "size(`ls -type polyCircularize`) == 1"),
    ("", "CreateNURBSSquare", "size(`ls -type nurbsCurve`) == 4"),
    ("circle -n a; select a;", "OffsetCurve", "size(`ls -type offsetCurve`) == 1"),
    ("circle -n a; select a;", "RebuildCurve", "size(`ls -type rebuildCurve`) == 1"),
    ("", "CreateNURBSCube", "size(`ls -type nurbsSurface`) == 6"),
    ("sphere -n a; cylinder -n b; select a b;", "IntersectSurfaces", "size(`ls -type intersectSurface`) == 1"),
    ("nurbsPlane -n a -w 10 -ax 0 1 0; circle -n b -nr 0 1 0 -r 2; move 0 3 0 b; select b a;", "ProjectCurveOnSurface", "size(`ls -type projectCurve`) == 1"),
    ("nurbsPlane -n a; select a;", "RebuildSurfaces", "size(`ls -type rebuildSurface`) == 1"),
    ("circle -n a; select a;", "BevelPlus", "size(`ls -type bevelPlus`) == 1"),
    ("polyCube -n a; select a.f[0];", "ConvertToFrozen", "1"),
    ("", "CreateLocator", "size(`ls -type locator`) == 1"),
    ("polyCube -n a; select a;", "CreateLattice", "size(`ls -type lattice`) == 1"),
    ("polyCube -n a; select a;", "CreateCluster", "size(`ls -type cluster`) == 1"),
    ("polyCube -n a; polyCube -n b; move 1 0 0 b; select a b;", "ParentConstraint", "abs(`getAttr b.tx` - 1) < 1e-6"),
    ("polyCube -n a; setKeyframe -at tx a; currentTime 5; setAttr a.tx 3; select a;", "SetKeyAnimated", "`keyframe -q -kc a.tx` == 2 && `keyframe -q -kc a.ty` == 0"),
    ("", "CreateCameraOnly", "size(`ls -type camera`) == 5"),
    ("polyPlane -n a; select a;", "CreateNCloth", "size(`ls -type nCloth`) == 1"),
    ("polyPlane -n a; select a;", "MakeCollideNCloth", "size(`ls -type collider`) == 1"),
    ("polyPlane -n a; select a;", "CreateHair", "size(`ls -type follicle`) == 64"),
    ("curve -d 1 -p 0 0 0 -p 1 0 0 -n a; select a;", "MakeCurvesDynamic", "size(`ls -type hairSystem`) == 1"),
];

#[test]
fn the_names_run_with_no_window() {
    for (setup, name, want) in CASES {
        let mut c = Core::new();
        ok(&mut c, setup);
        ok(&mut c, &format!("{name};"));
        assert_eq!(num(&mut c, &format!("int $r = ({want}); $r;")), 1.0, "{name}: not ({want})");
    }
}

#[test]
fn every_name_exists_and_its_command_does() {
    let mut c = Core::new();
    let table: Value = serde_json::from_str(&aztek_host::runtime_names::table().to_string()).unwrap();
    for x in table.as_array().unwrap() {
        let name = x["name"].as_str().unwrap();
        assert_eq!(num(&mut c, &format!("exists {name};")), 1.0, "{name}");
        if x["kind"] == "command" {
            let run = x["run"].as_str().unwrap();
            assert_eq!(num(&mut c, &format!("exists {run};")), 1.0, "{name} runs {run}");
        }
    }
    assert!(c.mel_checked("NoSuchTool;").is_err());
}

#[test]
fn a_sculpting_name_picks_its_brush() {
    let mut c = Core::new();
    ok(&mut c, "SetMeshGrabUVTool;");
    assert_eq!(ok(&mut c, "sculptMeshCacheCtx -q -sculptTool;"), "grabUV");
}

/// Hair on a plane 10 wide: 2 by 2 follicles, each start curve 4 long and straight up.
fn hair(c: &mut Core) {
    ok(c, "polyPlane -n skin -w 10 -h 10; select skin; createHairSystem -uCount 2 -vCount 2 -pointsPerHair 5 -length 4;");
}

#[test]
fn hair_stands_on_the_surface_and_falls() {
    let mut c = Core::new();
    hair(&mut c);
    assert_eq!(num(&mut c, "size(`ls -type follicle`);"), 4.0);
    let tip = "string $f[] = `ls -type follicle`; string $o[] = `listConnections -sh true -d true -s false ($f[0] + \".outCurve\")`; float $p[] = `pointPosition -w ($o[0] + \".cv[4]\")`;";
    ok(&mut c, "currentTime 1;");
    assert!((num(&mut c, &format!("{tip} abs($p[1]);")) - 4.0).abs() < 1e-6);
    let side = num(&mut c, &format!("{tip} abs($p[0]);"));
    assert!((side - 2.5).abs() < 1e-6, "{side}: a quarter in from the edge");
    // Off its balance, it falls.
    ok(&mut c, "setAttr skin.rz 60;");
    ok(&mut c, "for ($i = 1; $i < 30; $i++) currentTime $i;");
    let upright = num(&mut c, "string $f[] = `ls -type follicle`; string $s[] = `listConnections -sh true ($f[0] + \".startPosition\")`; float $p[] = `pointPosition -w ($s[0] + \".cv[4]\")`; $p[1];");
    assert!(num(&mut c, &format!("{tip} $p[1];")) < upright - 0.5);
}

#[test]
fn the_hair_items_show_scale_and_set_curves() {
    let mut c = Core::new();
    hair(&mut c);
    let shown = |c: &mut Core, plug: &str| num(c, &format!("string $f[] = `ls -type follicle`; string $s[] = `listConnections ($f[0] + \".{plug}\")`; getAttr ($s[0] + \".visibility\");"));
    ok(&mut c, "select hairSystem1; displayHairCurves(\"start\", 1);");
    assert_eq!((shown(&mut c, "startPosition"), shown(&mut c, "outCurve")), (1.0, 0.0));
    ok(&mut c, "displayHairCurves(\"current\", 1);");
    assert_eq!((shown(&mut c, "startPosition"), shown(&mut c, "outCurve")), (0.0, 1.0));
    ok(&mut c, "select hairSystem1; scaleHairCtx; scaleHairContextPress; scaleHairBy 0.75; scaleHairBy 0.5;");
    let long = num(&mut c, "string $f[] = `ls -type follicle`; string $s[] = `listConnections -sh true ($f[0] + \".startPosition\")`; arclen $s[0];");
    assert!((long - 2.0).abs() < 1e-4, "half of 4, not {long}");
    // The start curves become the rest curves.
    ok(&mut c, "select `ls -type follicle`; setSelectedHairCurves \"start\" \"rest\";");
    assert_eq!(num(&mut c, "string $f[] = `ls -type follicle`; size(`listConnections ($f[0] + \".restPosition\")`);"), 1.0);
}

const CLOTH: &str = "polyPlane -n sheet -w 4 -h 4 -sx 6 -sy 6; move 0 5 0 sheet; select sheet; createCloth; string $cloth[] = `ls -type nCloth`; currentTime 1;";

#[test]
fn an_initial_state_is_where_the_cloth_starts() {
    let mut c = Core::new();
    ok(&mut c, CLOTH);
    ok(&mut c, "for ($i = 1; $i <= 12; $i++) currentTime $i;");
    let y = "float $p[] = `pointPosition -w sheet.vtx[0]`; $p[1];";
    let low = num(&mut c, y);
    assert!(low < 4.9, "it fell to {low}");
    ok(&mut c, "select sheet; SetInitialState; currentTime 1;");
    let start = num(&mut c, y);
    assert!((start - low).abs() < 1e-4, "starts at {start}, not {low}");
    ok(&mut c, "currentTime 2;");
    assert!(num(&mut c, y) < low, "and falls on from there");
    ok(&mut c, "select sheet; ClearInitialState; currentTime 1;");
    assert!((num(&mut c, y) - 5.0).abs() < 1e-6);
    // The input mesh shown, then the cloth again.
    ok(&mut c, "for ($i = 1; $i <= 12; $i++) currentTime $i; select sheet; displayNClothMesh \"input\";");
    assert!((num(&mut c, y) - 5.0).abs() < 1e-6);
    ok(&mut c, "displayNClothMesh \"current\";");
    assert!((num(&mut c, y) - low).abs() < 1e-6);
}

#[test]
fn cloth_cache_items() {
    let mut c = Core::new();
    let dir = std::env::temp_dir().join(format!("aztek_shelf_cache_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("sheet.azdc").to_string_lossy().replace('\\', "/");
    ok(&mut c, CLOTH);
    ok(&mut c, &format!("dynCache -create -startTime 1 -endTime 8 -file \"{file}\" $cloth[0];"));
    let y = "float $p[] = `pointPosition -w sheet.vtx[0]`; $p[1];";
    ok(&mut c, "for ($i = 1; $i <= 6; $i++) currentTime $i;");
    let cached = num(&mut c, y);
    // Twice the gravity: the cache still plays as it was, and off, the cloth is solved again.
    ok(&mut c, "string $s[] = `ls -type solver`; setAttr ($s[0] + \".gravity\") 19.62; for ($i = 1; $i <= 6; $i++) currentTime $i;");
    assert!((num(&mut c, y) - cached).abs() < 1e-4);
    ok(&mut c, "select sheet; setCacheEnable 0 1 {}; for ($i = 1; $i <= 6; $i++) currentTime $i;");
    let solved = num(&mut c, y);
    assert!(solved < cached - 0.01, "{solved} against {cached}");
    ok(&mut c, "select sheet; setCacheEnable 1 1 {}; for ($i = 1; $i <= 6; $i++) currentTime $i;");
    assert!((num(&mut c, y) - cached).abs() < 1e-4);
    // Frame 6 solved again; frame 5 as it was.
    ok(&mut c, "for ($i = 1; $i <= 5; $i++) currentTime $i;");
    let five = num(&mut c, y);
    ok(&mut c, "select sheet; currentTime 6; doReplaceNclothCacheFrames 1 1 10 1 1 0 0 \"\" \"\" \"\" 1 1 0; for ($i = 1; $i <= 6; $i++) currentTime $i;");
    assert!((num(&mut c, y) - solved).abs() < 1e-3);
    ok(&mut c, "for ($i = 1; $i <= 5; $i++) currentTime $i;");
    assert!((num(&mut c, y) - five).abs() < 1e-4);
    ok(&mut c, "select sheet; deleteNclothCache;");
    assert!(!dir.join("sheet.azdc").exists());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn render_diagnostics_reports_what_is_not_honoured() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n a; string $m = `shadingNode -asShader shadingMap`; string $g = `sets -renderable true -noSurfaceShader true -empty`; connectAttr ($m + \".outColor\") ($g + \".surfaceShader\"); sets -e -forceElement $g a;");
    let v = ok(&mut c, "RenderDiagnostics;");
    assert!(v.to_string().contains("shadingMap"), "{v}");
}

#[test]
fn a_name_the_shell_has_runs_in_the_scripts_order() {
    let mut c = Core::new();
    // As the shell does at start.
    aztek_host::ui_cmds::register_ui_names(&mut c.s, &serde_json::json!([["ProjectCurveOnSurface", "Project Curve on Surface", "Surfaces"]]));
    ok(&mut c, "nurbsPlane -n a -w 10 -ax 0 1 0; circle -n b -nr 0 1 0 -r 2; move 0 3 0 b; select b a; ProjectCurveOnSurface; select -cl;");
    assert_eq!(ok(&mut c, "size(`ls -type projectCurve`)"), serde_json::json!(1));
}
