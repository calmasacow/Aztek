//! The #1940 multi-procedure batch: NURBS reparameterization, the Attribute Editor reset, movie lookup, attribute
//! presets, Hypergraph state, the sculpt reset, curve knot selection, preset blending, panel renderers, nParticle
//! setup, shelf labels, the Rendering shelf, material soloing, and the UV sculpt and UV tweak tool pages.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, s: &str) -> Value {
    c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}

fn text(c: &mut Core, s: &str) -> String {
    ok(c, s).as_str().unwrap_or_else(|| panic!("{s} is not a string")).to_string()
}

fn num(c: &mut Core, s: &str) -> i64 {
    ok(c, s).as_i64().unwrap_or_else(|| panic!("{s} is not a number"))
}

fn number(c: &mut Core, s: &str) -> f64 {
    ok(c, s).as_f64().unwrap_or_else(|| panic!("{s} is not a number"))
}

fn flag(c: &mut Core, s: &str) -> bool {
    ok(c, s).as_bool().unwrap_or_else(|| panic!("{s} is not a bool"))
}

fn err(c: &mut Core, s: &str) -> String {
    match c.mel_checked(s) {
        Ok(v) => panic!("{s}: expected an error, got {v:?}"),
        Err(e) => e,
    }
}

fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1940.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

const FILES: &[(&str, &[&str])] = &[
    ("reparamSurfaces", &["reparamSurfaces", "reparameterizeNurbsSurface"]),
    ("resetAE", &["deferredResetAE", "resetAE"]),
    ("runMovie", &["findMovieWithSuffix", "runMovie"]),
    ("saveAttrPreset", &["createAttrPreset", "saveAttrPreset"]),
    ("saveHypergraphSettings", &["findSavedHypergraphPanelName", "saveHypergraphSettings"]),
    ("sculptMeshCacheValues_ResetTool", &["sculptMeshCacheValues_ResetTool", "sculptMeshCacheValues_ResetToolUI"]),
    ("selectAllCurveKnots", &["selectActiveCurveKnots", "selectAllCurveKnots"]),
    ("setPresetBlend", &["restorePresetBlend", "setPresetBlend"]),
    ("setRendererInModelPanel", &["setRendererAndOverrideInModelPanel", "setRendererInModelPanel"]),
    ("setupNParticleConnections", &["initNParticleForStyle", "setupNParticleConnections"]),
    ("shelfLabel", &["shelfLabel_melToUI", "shelfLabel_uiToMel"]),
    ("shelf_Rendering", &["shelf_Rendering", "updateRenderShelfRendererSpecificUI"]),
    ("soloSelectedMaterial", &["soloMaterialNode", "soloSelectedMaterial"]),
    ("texSculptCacheContextMM", &["setToolToLastTool", "texSculptCacheContextMM"]),
    ("texSculptCacheContextValues", &["texSculptBrushInfo", "texSculptCacheContextValues"]),
    ("texTweakUVValues", &["texTweakUVSnapCB", "texTweakUVValues"]),
];

#[test]
fn ledger_rows_are_done_and_defined() {
    let rows = rows();
    assert_eq!(rows.len(), 32, "ledger rows for this batch");
    assert_eq!(FILES.len(), 16, "files in this batch");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{} is not done", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(num(&mut c, &format!("exists {};", row[0])), 1, "{}", row[0]);
    }
}

#[test]
fn every_file_sources_and_defines_its_procedures() {
    let mut c = Core::new();
    for (file, procs) in FILES {
        ok(&mut c, &format!("source {file};"));
        for p in *procs {
            assert_eq!(num(&mut c, &format!("exists {p};")), 1, "{file}: {p}");
        }
    }
}

#[test]
fn reparameterizing_a_surface_puts_its_knots_at_zero_and_one() {
    let mut c = Core::new();
    ok(&mut c, "source reparamSurfaces; nurbsPlane -n issue1940Plane;");
    ok(&mut c, "select -replace issue1940Plane; reparamSurfaces();");
    ok(&mut c, "select -replace issue1940PlaneShape;");
    let knots = ok(&mut c, "nurbsSurfaceKnotsAlongU();");
    let list = knots.as_array().unwrap();
    assert!((list.first().unwrap().as_f64().unwrap() - 0.0).abs() < 1e-9);
    assert!((list.last().unwrap().as_f64().unwrap() - 1.0).abs() < 1e-9);
    // A range other than 0 to 1 is reported rather than silently changed.
    assert_eq!(num(&mut c, "reparameterizeNurbsSurface(\"issue1940PlaneShape\", 0, 10, 0, 10);"), 0);
}

#[test]
fn the_attribute_editor_reset_touches_only_what_exists() {
    let mut c = Core::new();
    ok(&mut c, "source resetAE; global string $gAttributeEditorWindowName; $gAttributeEditorWindowName = \"\"; resetAE();");
    ok(&mut c, "global string $gAEFocusNode; $gAEFocusNode = \"issue1940NoNode\"; deferredResetAE(\"issue1940NoNode\", \"auto\", 3);");
    ok(&mut c, "deferredResetAE(\"issue1940NoNode\", \"auto\", 0);");
}

#[test]
fn movie_lookup_tries_each_suffix_and_reports_a_missing_movie() {
    let mut c = Core::new();
    ok(&mut c, "source runMovie;");
    let dir = std::env::temp_dir().join(format!("aztek_issue1940_movies_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("quickStart")).unwrap();
    std::fs::write(dir.join("quickStart/hero.mp4"), b"movie").unwrap();
    ok(&mut c, &format!("putenv \"MAYA_MOVIE_DIR\" \"{}\";", dir.to_string_lossy().replace('\\', "/")));
    assert_eq!(
        text(&mut c, "findMovieWithSuffix(\"/tmp/nowhere\", \"hero\", {\".mov\", \".mp4\"});"),
        ""
    );
    let found = text(&mut c, &format!("findMovieWithSuffix(\"{}/quickStart\", \"hero\", {{\".mov\", \".mp4\"}});", dir.to_string_lossy().replace('\\', "/")));
    assert!(found.ends_with("hero.mp4"), "{found}");
    assert!(err(&mut c, "runMovie(\"missingMovie\");").contains("cannot find"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn an_attribute_preset_is_written_from_the_node_values() {
    let mut c = Core::new();
    ok(&mut c, "source saveAttrPreset; createNode transform -n issue1940PresetNode; addAttr -longName issueWeight -attributeType double -defaultValue 0.25 issue1940PresetNode;");
    let name = format!("issuePreset{}", std::process::id());
    let path = text(&mut c, &format!("saveAttrPreset(\"issue1940PresetNode\", \"{name}\", 1);"));
    assert!(path.ends_with(&format!("{name}.mel")), "{path}");
    let body = std::fs::read_to_string(&path).expect("the preset is written");
    assert!(body.contains("startAttrPreset"), "{body}");
    assert!(body.contains("issueWeight"), "{body}");
    assert!(body.contains("endAttrPreset"), "{body}");
    std::fs::remove_file(&path).ok();
}

#[test]
fn hypergraph_panel_states_are_kept_by_panel_name() {
    let mut c = Core::new();
    ok(&mut c, "source saveHypergraphSettings;");
    ok(&mut c, "global string $gSavedHypergraphPanelNames[]; $gSavedHypergraphPanelNames = {\"hyperGraphPanel1\", \"hyperGraphPanel2\"};");
    assert_eq!(num(&mut c, "findSavedHypergraphPanelName(\"hyperGraphPanel2\");"), 1);
    assert_eq!(num(&mut c, "findSavedHypergraphPanelName(\"none\");"), -1);
    ok(&mut c, "saveHypergraphSettings();");
}

#[test]
fn the_sculpt_reset_keeps_its_factory_values() {
    let mut c = Core::new();
    ok(&mut c, "source sculptMeshCacheValues_ResetTool; optionVar -stringValue sculptMeshCache_mode \"Smooth\";");
    ok(&mut c, "sculptMeshCacheValues_ResetTool(\"sculptMeshCacheCtx1\");");
    assert!((number(&mut c, "optionVar -q sculptMeshCache_size;") - 25.0).abs() < 1e-9);
    assert!((number(&mut c, "optionVar -q sculptMeshCache_strength;") - 100.0).abs() < 1e-9);
    assert_eq!(num(&mut c, "optionVar -q sculptMeshCache_displayWireframe;"), 1);
    ok(&mut c, "sculptMeshCacheValues_ResetToolUI(\"sculptMeshCacheCtx1\");");
}

#[test]
fn every_curve_knot_becomes_a_selection_item() {
    let mut c = Core::new();
    ok(&mut c, "source selectAllCurveKnots; curve -n issue1940Curve -p 0 0 0 -p 1 0 0 -p 1 1 0 -p 2 1 0;");
    ok(&mut c, "select -replace issue1940Curve; selectActiveCurveKnots();");
    let selected = ok(&mut c, "ls -selection;");
    assert!(
        selected.as_array().is_some_and(|a| a.iter().any(|v| v.as_str().is_some_and(|s| s.contains(".u[")))),
        "{selected:?}"
    );
}

#[test]
fn preset_blending_holds_and_restores_the_values() {
    let mut c = Core::new();
    ok(&mut c, "source setPresetBlend; global float $gPresetBrushShapeBlend = 0.2; global float $gPresetBrushShadeBlend = 0.3; global int $gPresetBlending = 0;");
    ok(&mut c, "setPresetBlend(0.7, 0.8);");
    assert!((number(&mut c, "global float $gPresetBrushShapeBlend; $gPresetBrushShapeBlend;") - 0.7).abs() < 1e-9);
    assert_eq!(num(&mut c, "global int $gPresetBlending; $gPresetBlending;"), 1);
    ok(&mut c, "restorePresetBlend();");
    assert!((number(&mut c, "global float $gPresetBrushShapeBlend; $gPresetBrushShapeBlend;") - 0.2).abs() < 1e-9);
    assert_eq!(num(&mut c, "global int $gPresetBlending; $gPresetBlending;"), 0);
}

#[test]
fn a_panel_renderer_is_set_and_an_override_kept() {
    let mut c = Core::new();
    ok(&mut c, "source setRendererInModelPanel;");
    ok(&mut c, "setRendererInModelPanel(\"vp2\", \"modelPanel4\");");
    ok(&mut c, "setRendererAndOverrideInModelPanel(\"vp2\", \"issue1940Override\", \"modelPanel4\");");
    assert_eq!(text(&mut c, "optionVar -q modelPanelOverride_modelPanel4;"), "issue1940Override");
    ok(&mut c, "setRendererAndOverrideInModelPanel(\"vp2\", \"\", \"modelPanel4\");");
    assert_eq!(ok(&mut c, "optionVar -exists modelPanelOverride_modelPanel4;"), serde_json::json!(false));
}

#[test]
fn np_article_styles_are_kept_when_the_node_has_no_such_attributes() {
    let mut c = Core::new();
    ok(&mut c, "source setupNParticleConnections; polyCube -n issue1940Particle;");
    ok(&mut c, "optionVar -stringValue NParticleStyle \"Balls\"; initNParticleForStyle(\"issue1940Particle\");");
    assert_eq!(text(&mut c, "optionVar -q NParticleStyle;"), "Balls");
    ok(&mut c, "select -replace issue1940Particle; setupNParticleConnections(\"issue1940Particle\");");
    assert_eq!(ok(&mut c, "ls -selection;"), serde_json::json!(["issue1940Particle"]));
    ok(&mut c, "setupNParticleConnections(\"issue1940NoParticle\");");
}

#[test]
fn shelf_labels_round_trip_without_a_catalog() {
    let mut c = Core::new();
    ok(&mut c, "source shelfLabel;");
    assert_eq!(text(&mut c, "shelfLabel_melToUI(\"Polygons\");"), "Polygons");
    assert_eq!(text(&mut c, "shelfLabel_uiToMel(\"Polygons\");"), "Polygons");
    assert_eq!(text(&mut c, "shelfLabel_melToUI(\"CustomShelf\");"), "CustomShelf");
}

#[test]
fn the_rendering_shelf_builds_its_buttons_and_updates() {
    let mut c = Core::new();
    ok(&mut c, "source shelf_Rendering; window issue1940ShelfWin; shelfLayout -width 600 Rendering;");
    ok(&mut c, "shelf_Rendering();");
    let children = ok(&mut c, "shelfLayout -query -childArray Rendering;");
    assert!(children.as_array().is_some_and(|a| a.len() >= 20), "{children:?}");
    ok(&mut c, "updateRenderShelfRendererSpecificUI();");
    ok(&mut c, "deleteUI -window issue1940ShelfWin;");
}

#[test]
fn a_material_is_soloed_through_a_hidden_surface_shader() {
    let mut c = Core::new();
    ok(&mut c, "source soloSelectedMaterial; createNode lambert -n issue1940Mat; createNode shadingEngine -n issue1940SG;");
    ok(&mut c, "connectAttr issue1940Mat.outColor issue1940SG.surfaceShader; select -replace issue1940Mat;");
    ok(&mut c, "soloSelectedMaterial();");
    assert_eq!(num(&mut c, "attributeExists soloShader issue1940SG;"), 1);
    assert!(flag(&mut c, "objExists vp2_soloShader;"));
    // A surface shader clears the soloing.
    ok(&mut c, "createNode surfaceShader -n issue1940Surface; select -replace issue1940Surface; soloSelectedMaterial();");
    assert_eq!(text(&mut c, "connectionInfo -sfd issue1940SG.soloShader;"), "");
}

#[test]
fn the_uv_sculpt_marking_menu_and_page_follow_the_saved_tool() {
    let mut c = Core::new();
    ok(&mut c, "source texSculptCacheContextMM; source texSculptCacheContextValues; window issue1940SculptWin; popupMenu issue1940SculptMenu;");
    ok(&mut c, "texSculptCacheContextMM(\"issue1940\", \"issue1940Cmd\");");
    assert_eq!(num(&mut c, "menu -q -numberOfItems issue1940SculptMenu;"), 6);
    ok(&mut c, "global string $gLastUVBrushMode; $gLastUVBrushMode = \"Grab\";");
    ok(&mut c, "setToolToLastTool(\"issue1940\");");
    ok(&mut c, "deleteUI -window issue1940SculptWin;");
    ok(&mut c, "window issue1940SculptPageWin; columnLayout issue1940SculptColumn; floatSliderGrp -min 0 -max 100 texSculptFalloffSize_FSG; floatSliderGrp -min 0 -max 100 texSculptFalloffStrength_FSG; optionMenuGrp texSculptCacheFalloffType_OMG; menuItem; menuItem; menuItem; optionMenuGrp texSculptGrabDirection_OMG; menuItem; menuItem; menuItem; checkBoxGrp texSculptTwist_CBG; checkBoxGrp texSculptInvert_CBG; checkBoxGrp texSculptBrushRing_CBG;");
    ok(&mut c, "optionVar -floatValue texSculpt_size 40; optionVar -floatValue texSculpt_strength 60; optionVar -stringValue texSculpt_mode \"Grab\"; texSculptCacheContextValues(\"texSculptCacheContext1\");");
    assert!((number(&mut c, "floatSliderGrp -q -value texSculptFalloffSize_FSG;") - 40.0).abs() < 1e-9);
    assert!((number(&mut c, "floatSliderGrp -q -value texSculptFalloffStrength_FSG;") - 60.0).abs() < 1e-9);
    assert_eq!(num(&mut c, "optionMenuGrp -q -select texSculptCacheFalloffType_OMG;"), 2);
    ok(&mut c, "deleteUI -window issue1940SculptPageWin;");
}

#[test]
fn the_uv_tweak_page_reads_and_writes_the_tolerance() {
    let mut c = Core::new();
    ok(&mut c, "source texTweakUVValues; window issue1940TweakWin; columnLayout issue1940TweakColumn; floatSliderGrp -min 0 -max 10 textureTweakToolSnap;");
    ok(&mut c, "optionVar -floatValue texTweakUVTolerance 3.5; texTweakUVValues(\"texTweakUVContext1\");");
    assert!((number(&mut c, "floatSliderGrp -q -value textureTweakToolSnap;") - 3.5).abs() < 1e-9);
    ok(&mut c, "floatSliderGrp -edit -value 4.5 textureTweakToolSnap; texTweakUVSnapCB(\"\", \"texTweakUVContext1\");");
    assert!((number(&mut c, "optionVar -q texTweakUVTolerance;") - 4.5).abs() < 1e-9);
    ok(&mut c, "deleteUI -window issue1940TweakWin;");
}
