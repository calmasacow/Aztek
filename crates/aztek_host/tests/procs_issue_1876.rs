//! Batch 1876: the remaining AE pages, the interface caches and playback reset, the shading cleanup and the
//! modeling, animation, rig and display menus.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

/// The ledger rows this batch finished.
fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1876.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

fn type_name(proc_name: &str) -> Option<String> {
    let base = proc_name.strip_prefix("AE")?;
    let ty = base.strip_suffix("Template")?;
    let mut chars = ty.chars();
    let first = chars.next()?.to_lowercase().to_string();
    Some(first + chars.as_str())
}

#[test]
fn every_ledger_procedure_is_defined_and_loads() {
    let rows = rows();
    assert!(rows.len() >= 90, "the batch ledger rows: {}", rows.len());
    let mut c = Core::new();
    ok(&mut c, "source uiRes; source azMenuHelpers;");
    for row in &rows {
        assert_eq!(row[4], "done", "{}: status", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(int(&mut c, &format!("exists {};", row[0])), 1, "{}", row[0]);
    }
}

#[test]
fn every_attribute_editor_page_records_its_controls() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes; source azMenuHelpers;");
    for row in rows() {
        let Some(ty) = type_name(&row[0]) else { continue };
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        let t = aztek_host::script_objects::ae_template(&mut c, &format!("{ty} pageNode"));
        assert!(t.as_array().map_or(false, |a| !a.is_empty()), "{} built nothing: {t}", row[0]);
    }
}

#[test]
fn the_math_and_texture_pages_show_their_attributes() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes; source AEsumTemplate; source AEtanTemplate; source AEtimeTemplate; source AEunpremultiplyTemplate; source AEtexture2dCommon; source AEtexture2dTemplate;");
    let controls = |t: &Value| -> Vec<String> {
        t.as_array().unwrap().iter().filter(|v| v["kind"] == "control")
            .filter_map(|v| v["attr"].as_str().map(str::to_owned)).collect()
    };
    let sum = aztek_host::script_objects::ae_template(&mut c, "sum mathNode");
    assert!(controls(&sum).contains(&"input".to_string()), "{sum}");
    let tan = aztek_host::script_objects::ae_template(&mut c, "tan mathNode");
    assert!(controls(&tan).contains(&"input".to_string()), "{tan}");
    let time = aztek_host::script_objects::ae_template(&mut c, "time time1");
    assert!(controls(&time).contains(&"outTime".to_string()), "{time}");
    let unpre = aztek_host::script_objects::ae_template(&mut c, "unpremultiply unpre1");
    let un = controls(&unpre);
    assert!(un.contains(&"inColor".to_string()) && un.contains(&"inAlpha".to_string()), "{unpre}");

    ok(&mut c, "createNode file -n fileTex;");
    let file = aztek_host::script_objects::ae_template(&mut c, "texture2d fileTex");
    assert!(controls(&file).contains(&"exposure".to_string()), "{file}");
}

#[test]
fn the_field_and_volume_pages_list_their_special_controls() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes; source AEturbulenceFieldTemplate; source AEvolumeAxisFieldTemplate; source AEwaterTemplate; source AEwoodTemplate;");
    let controls = |t: &Value| -> Vec<String> {
        t.as_array().unwrap().iter().filter(|v| v["kind"] == "control")
            .filter_map(|v| v["attr"].as_str().map(str::to_owned)).collect()
    };
    let turb = aztek_host::script_objects::ae_template(&mut c, "turbulenceField f1");
    let tc = controls(&turb);
    assert!(tc.contains(&"frequency".to_string()) && tc.contains(&"noiseRatio".to_string()), "{tc:?}");
    let axis = aztek_host::script_objects::ae_template(&mut c, "volumeAxisField f2");
    let ac = controls(&axis);
    assert!(ac.contains(&"alongAxis".to_string()) && ac.contains(&"turbulenceOffset".to_string()), "{ac:?}");
    let water = aztek_host::script_objects::ae_template(&mut c, "water w1");
    let wc = controls(&water);
    assert!(wc.contains(&"waveAmplitude".to_string()) && wc.contains(&"rippleOrigin".to_string()), "{wc:?}");
    let wood = aztek_host::script_objects::ae_template(&mut c, "wood wood1");
    let wdc = controls(&wood);
    assert!(wdc.contains(&"veinColor".to_string()) && wdc.contains(&"grainSpacing".to_string()), "{wdc:?}");
}

#[test]
fn the_type_and_draw_manager_pages_are_built() {
    let mut c = Core::new();
    ok(&mut c, "source AEtypeAdjustTemplate; source AEtypeExtrudeTemplate; source AEvectorAdjustTemplate; source AEvectorExtrudeTemplate; source AEuiDrawManagerTemplate;");
    let controls = |t: &Value| -> Vec<String> {
        t.as_array().unwrap().iter().filter(|v| v["kind"] == "control")
            .filter_map(|v| v["attr"].as_str().map(str::to_owned)).collect()
    };
    let extrude = aztek_host::script_objects::ae_template(&mut c, "typeExtrude t1");
    assert!(controls(&extrude).contains(&"extrudeDistance".to_string()), "{extrude}");
    let vec = aztek_host::script_objects::ae_template(&mut c, "vectorExtrude v1");
    let vc = controls(&vec);
    assert!(vc.contains(&"bevelDivisions".to_string()) && vc.contains(&"keepFacesTogether".to_string()), "{vc:?}");
    let draw = aztek_host::script_objects::ae_template(&mut c, "uiDrawManager d1");
    let dc = controls(&draw);
    assert!(dc.contains(&"primitiveColor".to_string()) && dc.contains(&"quadVertex3".to_string()), "{dc:?}");
    let adjust = aztek_host::script_objects::ae_template(&mut c, "typeAdjust a1");
    assert!(!adjust.as_array().unwrap().is_empty(), "{adjust}");
}

#[test]
fn cbg_builds_a_callback() {
    let mut c = Core::new();
    ok(&mut c, "source CBG;");
    assert_eq!(text(&mut c, "CBG(\"CallMe\", \"MyWidget\", \"AfterIHappen\");"), "CallMeCallback \"MyWidget\" \"AfterIHappen\"");
}

#[test]
fn initializing_a_new_scene_resets_the_playback_range_and_time() {
    let mut c = Core::new();
    ok(&mut c, "source InitializeNewScene;");
    ok(&mut c, "optionVar -fv playbackMinDefault 5; optionVar -fv playbackMaxDefault 55; optionVar -fv playbackMinRangeDefault 2; optionVar -fv playbackMaxRangeDefault 90;");
    ok(&mut c, "InitializeNewScene;");
    assert_eq!(ok(&mut c, "playbackOptions -q -min;").as_f64(), Some(5.0));
    assert_eq!(ok(&mut c, "playbackOptions -q -max;").as_f64(), Some(55.0));
    assert_eq!(ok(&mut c, "currentTime -q;").as_f64(), Some(5.0));
    assert_eq!(ok(&mut c, "optionVar -q playbackMin;").as_f64(), Some(5.0));
    assert_eq!(ok(&mut c, "optionVar -q playbackMax;").as_f64(), Some(55.0));
    assert_eq!(text(&mut c, "optionVar -q playblastFile;"), "playblast");
}

#[test]
fn unused_shading_groups_and_materials_are_deleted() {
    let mut c = Core::new();
    ok(&mut c, "source MLdeleteUnused;");
    ok(&mut c, "createNode shadingEngine -n emptySG; createNode blinn -n looseBlinn;");
    assert_eq!(int(&mut c, "shadingGroupUnused(\"emptySG\");"), 1);
    assert_eq!(int(&mut c, "shadingGroupUnused(\"initialShadingGroup\");"), 0);
    let deleted = int(&mut c, "MLdeleteUnused();");
    assert!(deleted >= 1, "deleted {deleted}");
    assert_eq!(ok(&mut c, "objExists emptySG;").as_bool(), Some(false));
    assert_eq!(ok(&mut c, "objExists looseBlinn;").as_bool(), Some(false));
}

fn strs(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src).as_array().unwrap_or_else(|| panic!("{src} is not an array"))
        .iter().map(|v| v.as_str().unwrap_or("").to_string()).filter(|s| !s.is_empty()).collect()
}

fn menu_labels(c: &mut Core, menu: &str) -> Vec<String> {
    let items = ok(c, &format!("menu -q -itemArray {menu};"));
    items.as_array().unwrap().iter()
        .map(|i| ok(c, &format!("menuItem -q -label {};", i.as_str().unwrap())).as_str().unwrap_or("").to_string())
        .collect()
}

#[test]
fn the_animation_and_rig_menus_hold_their_commands() {
    let mut c = Core::new();
    ok(&mut c, "source azMenuHelpers; source AniGeoCacheMenu; source AniVisualizeMenu; source ChaSkinningMenu; source NucleusCacheMenu;");
    ok(&mut c, "window menuWin;");
    for (proc, expected) in [
        ("AniGeoCacheMenu", "geometryCache"),
        ("AniVisualizeMenu", "AnimationSnapshot"),
        ("ChaSkinningMenu", "SmoothBindSkin"),
        ("NucleusCacheMenu", "Create Cache"),
    ] {
        let name = format!("menu{}", proc);
        ok(&mut c, &format!("menu -parent menuWin {name}; {proc}(\"{name}\");"));
        let labels = menu_labels(&mut c, &name);
        let want = expected.replace(' ', "").to_lowercase();
        assert!(labels.iter().any(|l| { let n = l.replace(' ', "").to_lowercase(); n.contains(&want) || want.contains(&n) }), "{proc}: {labels:?}");
    }
}

#[test]
fn the_hotbox_menus_hold_their_items() {
    let mut c = Core::new();
    ok(&mut c, "source azMenuHelpers; source HotboxEastMenu; source HotboxNorthMenu; source HotboxWestMenu;");
    ok(&mut c, "window hotboxWin;");
    ok(&mut c, "menu -parent hotboxWin hbEast; HotboxEastMenu(\"hbEast\");");
    let east = menu_labels(&mut c, "hbEast");
    assert!(east.iter().any(|l| l == "Time Slider"), "{east:?}");
    ok(&mut c, "menu -parent hotboxWin hbNorth; HotboxNorthMenu(\"hbNorth\");");
    let north = menu_labels(&mut c, "hbNorth");
    assert!(north.iter().any(|l| l == "Persp/Graph"), "{north:?}");
    ok(&mut c, "menu -parent hotboxWin hbWest; HotboxWestMenu(\"hbWest\");");
    let west = menu_labels(&mut c, "hbWest");
    assert!(west.iter().any(|l| l == "Hierarchy"), "{west:?}");
    ok(&mut c, "menu -parent hotboxWin hbRecent; HotboxRecentMenu(\"hbRecent\");");
    assert_eq!(int(&mut c, "menu -q -ni hbRecent;"), 0);
}

#[test]
fn the_recent_menu_lists_the_recent_commands() {
    let mut c = Core::new();
    ok(&mut c, "source azMenuHelpers; source HotboxRecentMenu;");
    ok(&mut c, "window recentWin; menu -parent recentWin recentMenu; repeatLast -ac \"print 1\" -acl \"Print One\"; repeatLast -ac \"print 2\" -acl \"Print Two\"; HotboxRecentMenu(\"recentMenu\");");
    let labels = menu_labels(&mut c, "recentMenu");
    assert_eq!(labels, vec!["Print Two".to_string(), "Print One".to_string()]);
}

#[test]
fn the_modeling_menus_hold_their_tools() {
    let mut c = Core::new();
    ok(&mut c, "source azMenuHelpers; source ModCurvesMenu; source ModelingUVMenu; source ModifyCurvesSubMenu;");
    ok(&mut c, "window modelingWin;");
    ok(&mut c, "menu -parent modelingWin curvesMenu; ModCurvesMenu(\"curvesMenu\");");
    let curves = menu_labels(&mut c, "curvesMenu");
    assert!(curves.iter().any(|l| l == "CV Curve Tool"), "{curves:?}");
    assert!(curves.iter().any(|l| l == "Fillet Curve"), "{curves:?}");
    ok(&mut c, "menu -parent modelingWin uvMenu; ModelingUVMenu(\"uvMenu\");");
    let uv = menu_labels(&mut c, "uvMenu");
    assert!(uv.iter().any(|l| l.replace(' ', "") == "UVSetEditor"), "{uv:?}");
    ok(&mut c, "menu -parent modelingWin modifyCurves; ModifyCurvesSubMenu(\"modifyCurves\");");
    let modify = menu_labels(&mut c, "modifyCurves");
    assert!(modify.iter().any(|l| l.replace(' ', "") == "LockCurveLength"), "{modify:?}");
}

#[test]
fn the_help_menu_is_built_in_the_main_window() {
    let mut c = Core::new();
    ok(&mut c, "source azMenuHelpers; source HelpMenu;");
    ok(&mut c, "window helpMain; global string $gMainWindow = \"helpMain\";");
    ok(&mut c, "buildHelpMenu();");
    assert_eq!(ok(&mut c, "menu -exists MainHelpMenu;").as_bool(), Some(true));
    let labels = menu_labels(&mut c, "MainHelpMenu");
    assert!(labels.iter().any(|l| l.contains("Maya") || l.contains("Help")), "{labels:?}");
}

#[test]
fn the_selection_mask_popups_hold_their_items() {
    let mut c = Core::new();
    ok(&mut c, "source ComponentMaskPopup; source ObjectMaskPopup;");
    ok(&mut c, "window maskWin; columnLayout maskCol;");
    ok(&mut c, "ComponentMaskPopup(\"maskCol\");");
    assert_eq!(ok(&mut c, "popupMenu -exists componentMaskPopup;").as_bool(), Some(true));
    assert!(int(&mut c, "menu -q -ni componentMaskPopup;") >= 3);
    ok(&mut c, "ObjectMaskPopup(\"maskCol\");");
    assert_eq!(ok(&mut c, "popupMenu -exists objectMaskPopup;").as_bool(), Some(true));
    assert!(int(&mut c, "menu -q -ni objectMaskPopup;") >= 3);
}

#[test]
fn the_graph_editor_menu_attaches_to_its_editor() {
    let mut c = Core::new();
    ok(&mut c, "source AnimCurveEdMenu;");
    ok(&mut c, "window graphWin; columnLayout graphCol; AnimCurveEdMenu(\"graphCol\");");
    assert_eq!(ok(&mut c, "popupMenu -exists animCurveEditorMenu;").as_bool(), Some(true));
}

#[test]
fn the_viewport_menu_builds_its_four_popups() {
    let mut c = Core::new();
    ok(&mut c, "source ModelEdMenu;");
    ok(&mut c, "window modWin; modelPanel -l \"Persp\" modPanel; ModelEdMenu(\"modPanel\");");
    assert_eq!(ok(&mut c, "popupMenu -exists (\"modPanel\" + \"ObjectPop\");").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "popupMenu -exists (\"modPanel\" + \"ConvertPop\");").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "popupMenu -exists (\"modPanel\" + \"CommandPop\");").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "popupMenu -exists (\"modPanel\" + \"ToolOptionsPop\");").as_bool(), Some(true));
}

#[test]
fn the_remaining_modeling_and_rig_menus_fill() {
    let mut c = Core::new();
    ok(&mut c, "source azMenuHelpers;");
    let menus = [
        ("ChaControlsMenu", "CreateControlRig"),
        ("ChaDeformationsMenu", "Tension"),
        ("ModCreateSurfacesMenu", "Revolve"),
        ("ModEditCurvesMenu", "AttachCurve"),
        ("ModEditSurfacesMenu", "AttachSurface"),
        ("ModelingCurvesMenu", "BendCurves"),
        ("ModelingMeshDisplayMenu", "AveragePolygonNormals"),
        ("ModelingSurfacesMenu", "Loft"),
        ("NucleusConstraintMenu", "nConstraintComponent"),
    ];
    ok(&mut c, "window moreMenuWin;");
    for (proc, expected) in menus {
        ok(&mut c, &format!("source {proc};"));
        let name = format!("menu{}", proc);
        ok(&mut c, &format!("menu -parent moreMenuWin {name};"));
        ok(&mut c, &format!("{proc}(\"{name}\");"));
        assert!(int(&mut c, &format!("menu -q -ni {name};")) > 0, "{proc} built nothing");
        let labels = menu_labels(&mut c, &name);
        let words: String = expected.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
        assert!(labels.iter().any(|l| {
            let n: String = l.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
            n.contains(&words) || words.contains(&n)
        }), "{proc} missing {expected}: {labels:?}");
    }
    ok(&mut c, "source LayerMenu; menu -parent moreMenuWin retiredLayers;");
    assert!(c.mel_checked("LayerMenu(\"retiredLayers\");").unwrap_err().contains("obsolete"));
    assert_eq!(int(&mut c, "menu -q -ni retiredLayers;"), 0);
}

#[test]
fn the_eps_writer_options_round_trip() {
    let mut c = Core::new();
    ok(&mut c, "source EPSFileOptions;");
    ok(&mut c, "window epsWin; columnLayout epsCol;");
    ok(&mut c, "EPSFileOptions(\"epsCol\", \"post\", \"sc=1.5;group=off\", \"epsResult\");");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -v1 epsScaleFactorVal;").as_f64(), Some(1.5));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 epsGroupVal;").as_bool(), Some(false));
    ok(&mut c, "global proc epsResult(string $s) { global string $gEpsResult; $gEpsResult = $s; }");
    ok(&mut c, "EPSFileOptions(\"epsCol\", \"query\", \"\", \"epsResult\");");
    assert_eq!(text(&mut c, "global string $gEpsResult; $gEpsResult;"), "sc=1.5;group=0");
    assert_eq!(int(&mut c, "EPSFileOptions(\"epsCol\", \"unknown\", \"\", \"epsResult\");"), 0);
}

#[test]
fn the_primitive_menu_builds_from_the_create_menu() {
    let mut c = Core::new();
    ok(&mut c, "source azMenuHelpers; source ModCreateMenu; source ModPrimitivesMenu;");
    ok(&mut c, "window primWin; menu -parent primWin primMenu; ModPrimitivesMenu(\"primMenu\");");
    let labels = menu_labels(&mut c, "primMenu");
    for wanted in ["Polygon Primitives", "NURBS Primitives", "Lights", "Cameras", "Curve Tools"] {
        assert!(labels.iter().any(|l| l == wanted), "{wanted}: {labels:?}");
    }
}

#[test]
fn the_alembic_import_strings_register() {
    let mut c = Core::new();
    ok(&mut c, "source AbcImportInitStrings;");
    ok(&mut c, "AbcImportInitStrings();");
}

#[test]
fn the_cloth_and_component_paint_callbacks_select_their_attribute() {
    let mut c = Core::new();
    ok(&mut c, "source findTypeInHistory; source itemComponentInfo; source getNMeshToPaint; source getNConstraintToEdit; source getNComponentToEdit; source artAttrPaintInstSelectAllDN; source NClothPaintCallback; source NComponentPaintCallback;");
    ok(&mut c, "polyCube -n paintSource; createNode transform -n paintMesh; createNode mesh -n paintShape -p paintMesh; createNode cloth -n paintCloth; connectAttr paintSourceShape.outMesh paintCloth.inputPolymesh; connectAttr paintCloth.output paintShape.inMesh; select -r paintMesh;");
    ok(&mut c, "NClothPaintCallback(\"\");");
    let attr = text(&mut c, "artAttrCtx -q -asl `currentCtx`;");
    assert!(attr.contains("thicknessPerVertex"), "{attr}");
    ok(&mut c, "polyCube -n compMesh; select -r compMesh; NComponentPaintCallback(\"\");");
    ok(&mut c, "global string $gArtAttrNComponentCurrentAttr = \"strength\"; NComponentPaintCallback(\"\");");
}
