//! The #1936 multi-procedure batch: IK effector pinning, attribute duplication, duplicate references, soft body creation,
//! skin weight maps, the Humanoid IK selection refresh, file texture placement, flow along motion paths, the Humanoid IK
//! editor layout, the active nucleus, action characters, collision objects, render pass presets, the image size dialog,
//! GPU cache options and the nBase particle attributes.
//!
//! Where the host lacks a command, the procedure keeps the documented state in an option variable or reports the missing
//! command; the gaps are in `docs/SCRIPT_GAPS.md`.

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
        .filter(|l| l.contains("procs_issue_1936.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

const FILES: &[(&str, &[&str])] = &[
    ("doPinHikEffectors", &["checkMultiSelectPinState", "doPinHikEffectors"]),
    ("duplicateAttr", &["duplicateAttr", "duplicateAttrMain"]),
    ("duplicateReference", &["assembleDuplicateReferenceCmd", "duplicateReference"]),
    ("dynCreateSoft", &["dynCreateSoft", "dynCreateSoftHelper"]),
    ("exportSkinMap", &["exportSkinMap", "exportSkinWeightMap"]),
    ("fbikDoSelectionChanged", &["fbikDoSelectionChanged", "fbikDoSelectionChangedImp"]),
    ("fileTexturePlacementConnect", &["fileTexturePlacementConnect", "fileTexturePlacementConnectNoEcho"]),
    ("flowObjects", &["flowObject", "flowObjects"]),
    ("genericHIKLayout", &["genericHIKLayout", "hikNiceLabel"]),
    ("getActiveNucleusNode", &["getActiveNucleusNode", "setActiveNucleusNode"]),
    ("getCharactersForAction", &["getCharactersForAction", "getHighlightedCharacters"]),
    ("getCollisionObjects", &["getCollisionObjectPath", "getCollisionObjects"]),
    ("getRenderPassPresets", &["getRenderPassPresets", "renderPassDefaultName"]),
    ("glImageSizeWin", &["glImageSizeWin", "okayRS"]),
    ("gpuCacheOptions", &["gpuCacheOptions", "selectLocationForTextField"]),
    ("hideParticleAttrs", &["hideAllParticleAttrs", "hideParticleAttrs"]),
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
fn effector_pinning_round_trips_and_a_mixed_selection_reads_minus_one() {
    let mut c = Core::new();
    ok(&mut c, "source doPinHikEffectors; createNode transform -n issue1936EffA; createNode transform -n issue1936EffB;");
    assert_eq!(num(&mut c, "checkMultiSelectPinState(\"issue1936EffA\", 1);"), 0);
    ok(&mut c, "doPinHikEffectors(\"1\", {\"1\", \"issue1936EffA\", \"0\"});");
    assert_eq!(num(&mut c, "optionVar -q hikPinState_issue1936EffA;"), 1);
    ok(&mut c, "select -replace issue1936EffA;");
    assert_eq!(num(&mut c, "checkMultiSelectPinState(\"issue1936EffA\", 1);"), 1);
    ok(&mut c, "select -replace issue1936EffA issue1936EffB;");
    assert_eq!(num(&mut c, "checkMultiSelectPinState(\"issue1936EffA\", 1);"), -1);
    // Toggling translation off, then rotation on, walks through the shared state.
    ok(&mut c, "doPinHikEffectors(\"1\", {\"1\", \"issue1936EffA\", \"0\", \"1\"});");
    assert_eq!(num(&mut c, "optionVar -q hikPinState_issue1936EffA;"), 1);
    ok(&mut c, "doPinHikEffectors(\"1\", {\"2\", \"issue1936EffA\", \"0\", \"1\"});");
    assert_eq!(num(&mut c, "optionVar -q hikPinState_issue1936EffA;"), 3);
    ok(&mut c, "doPinHikEffectors(\"1\", {\"1\", \"issue1936EffB\", \"1\", \"0\"});");
    assert_eq!(num(&mut c, "optionVar -q hikPinState_issue1936EffB;"), 1);
}

#[test]
fn attribute_duplication_copies_the_default_range_name_and_keyable_state() {
    let mut c = Core::new();
    ok(&mut c, "source duplicateAttr; createNode transform -n issue1936AttrSrc; createNode transform -n issue1936AttrB; createNode transform -n issue1936AttrC;");
    ok(&mut c, "addAttr -longName weight -niceName \"Paint Weight\" -defaultValue 0.5 -minValue 0 -maxValue 1 issue1936AttrSrc;");
    ok(&mut c, "setAttr -keyable false issue1936AttrSrc.weight; addAttr -longName weight -attributeType double issue1936AttrB;");
    ok(&mut c, "duplicateAttrMain({\"issue1936AttrSrc\", \"issue1936AttrB\", \"issue1936AttrC\"}, {\"weight\"});");
    // Both destinations get the attribute, and its keyable state follows the source, not a default.
    assert_eq!(num(&mut c, "attributeExists weight issue1936AttrB;"), 1);
    assert_eq!(num(&mut c, "attributeExists weight issue1936AttrC;"), 1);
    assert!((number(&mut c, "addAttr -q -defaultValue issue1936AttrC.weight;") - 0.5).abs() < 1e-9);
    assert!((number(&mut c, "addAttr -q -minValue issue1936AttrC.weight;") - 0.0).abs() < 1e-9);
    assert!((number(&mut c, "addAttr -q -maxValue issue1936AttrC.weight;") - 1.0).abs() < 1e-9);
    assert_eq!(text(&mut c, "addAttr -q -niceName issue1936AttrC.weight;"), "Paint Weight");
    assert_eq!(ok(&mut c, "getAttr -keyable issue1936AttrC.weight;"), serde_json::json!(false));
    assert_eq!(ok(&mut c, "getAttr -keyable issue1936AttrB.weight;"), serde_json::json!(false));
    // Running it again leaves the attributes alone instead of failing on a duplicate name.
    ok(&mut c, "duplicateAttrMain({\"issue1936AttrSrc\", \"issue1936AttrB\", \"issue1936AttrC\"}, {\"weight\"});");
}

#[test]
fn duplicate_references_take_the_stored_reference_options() {
    let mut c = Core::new();
    ok(&mut c, "source duplicateReference;");
    ok(&mut c, "optionVar -intValue referenceOptionsLocator 1; optionVar -intValue referenceOptionsGrouping 1; optionVar -intValue referenceOptionsShareDisplayLayers 1; optionVar -intValue referenceOptionsShareShaders 1; optionVar -stringValue referenceOptionsGroupName \"refGroup\";");
    let command = text(&mut c, "assembleDuplicateReferenceCmd(\"ns1\", \"/tmp/scene.ma\");");
    assert!(command.contains("-reference -namespace \"ns1\""), "{command}");
    assert!(command.contains("-groupReference"), "{command}");
    assert!(command.contains("-groupName refGroup"), "{command}");
    assert!(command.contains("-groupLocator"), "{command}");
    assert!(command.contains("-sharedNodes displayLayers"), "{command}");
    assert!(command.contains("-sharedNodes shadingNetworks"), "{command}");
    assert!(command.contains("/tmp/scene.ma"), "{command}");
    // No selection means nothing to duplicate, and that is not an error.
    ok(&mut c, "select -clear; duplicateReference(0, \"\");");

    // A real reference is duplicated and its new nodes are selected.
    let dir = std::env::temp_dir().join(format!("aztek_issue1936_ref_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("referenced.ma");
    ok(&mut c, "polyCube -n issue1936RefCube;");
    ok(&mut c, &format!("file -rename \"{}\"; file -save -type mayaAscii; file -new -force;", file.to_string_lossy().replace('\\', "/")));
    ok(&mut c, &format!("file -reference -namespace issue1936Ref \"{}\";", file.to_string_lossy().replace('\\', "/")));
    ok(&mut c, "select -replace issue1936Ref:issue1936RefCube;");
    ok(&mut c, "duplicateReference(0, \"\");");
    let selected = ok(&mut c, "ls -selection;");
    assert!(
        selected.as_array().is_some_and(|a| !a.is_empty()),
        "the duplicated reference's nodes are selected: {selected:?}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn soft_body_creation_checks_the_selection_before_reporting_the_missing_command() {
    let mut c = Core::new();
    ok(&mut c, "source dynCreateSoft; polyCube -n issue1936SoftCube; select -r issue1936SoftCube;");
    let message = err(&mut c, "dynCreateSoft(0, 0, 0, 0.5, 1);");
    assert!(message.contains("no Soft body command"), "{message}");
    // The duplicate is made before the missing command is reported, and is left in the scene.
    let transforms = ok(&mut c, "ls -type transform;");
    assert!(
        transforms.as_array().is_some_and(|a| a.iter().any(|v| v.as_str().is_some_and(|n| n != "issue1936SoftCube" && n.contains("issue1936SoftCube")))),
        "the duplicate is left in the scene: {transforms:?}"
    );
    ok(&mut c, "select -clear;");
    assert!(err(&mut c, "dynCreateSoft(0, 0, 0, 0.5, 1);").contains("nothing selected"));
    ok(&mut c, "createNode transform -n issue1936NotGeometry; select -r issue1936NotGeometry;");
    assert!(err(&mut c, "dynCreateSoft(0, 0, 0, 0.5, 1);").contains("cannot be made"));
}

#[test]
fn the_skin_weight_map_writes_a_master_file_and_the_exported_weights() {
    let mut c = Core::new();
    ok(&mut c, "source exportSkinMap; polyCube -n issue1936SkinCube; joint -n issue1936Joint1; joint -n issue1936Joint2;");
    ok(&mut c, "skinCluster -n issue1936Skin issue1936Joint1 issue1936Joint2 issue1936SkinCube; select -r issue1936SkinCube;");
    let dir = std::env::temp_dir().join(format!("aztek_issue1936_skin_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let master = dir.join("hero.weightMap");
    assert_eq!(num(&mut c, &format!("exportSkinWeightMap(0, \"{}\", \"png\");", master.to_string_lossy().replace('\\', "/"))), 1);
    let body = std::fs::read_to_string(&master).expect("the master weight map is written");
    assert!(body.contains("issue1936SkinCube"), "{body}");
    assert!(body.contains("issue1936Joint1") && body.contains("issue1936Joint2"), "{body}");
    let line = body.lines().find(|l| l.contains("issue1936Joint1")).unwrap();
    assert_eq!(line.split('\t').count(), 3, "{line}");
    let map = dir.join("hero").join("hero_0.xml");
    assert!(map.is_file(), "the weights file is written: {}", map.display());
    assert!(std::fs::read_to_string(&map).unwrap().contains("deformerWeight"));
    // A selection with no skin reports why it cannot export.
    ok(&mut c, "select -clear; polyCube -n issue1936PlainCube; select -r issue1936PlainCube;");
    assert!(err(&mut c, &format!("exportSkinWeightMap(0, \"{}\", \"png\");", master.to_string_lossy().replace('\\', "/"))).contains("skinned"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_humanoid_ik_selection_refresh_keeps_the_selection() {
    let mut c = Core::new();
    ok(&mut c, "source fbikDoSelectionChanged; polyCube -n issue1936SelA; polyCube -n issue1936SelB; select -r issue1936SelA issue1936SelB;");
    ok(&mut c, "fbikDoSelectionChanged();");
    assert_eq!(ok(&mut c, "ls -selection;"), serde_json::json!(["issue1936SelA", "issue1936SelB"]));
    ok(&mut c, "fbikDoSelectionChangedImp();");
    assert_eq!(ok(&mut c, "ls -selection;"), serde_json::json!(["issue1936SelA", "issue1936SelB"]));
}

#[test]
fn file_texture_placement_connects_every_placement_attribute() {
    let mut c = Core::new();
    ok(&mut c, "source fileTexturePlacementConnect; createNode file -n issue1936File; createNode place2dTexture -n issue1936Place;");
    ok(&mut c, "fileTexturePlacementConnectNoEcho(\"issue1936File\", \"issue1936Place\");");
    assert!(flag(&mut c, "isConnected issue1936Place.repeatUV issue1936File.repeatUV;"));
    assert!(flag(&mut c, "isConnected issue1936Place.coverage issue1936File.coverage;"));
    // The echoing variant does the same.
    ok(&mut c, "fileTexturePlacementConnect(\"issue1936File\", \"issue1936Place\");");
    assert!(flag(&mut c, "isConnected issue1936Place.stagger issue1936File.stagger;"));
    // Nodes of another type are left alone.
    ok(&mut c, "createNode transform -n issue1936NotFile; fileTexturePlacementConnectNoEcho(\"issue1936NotFile\", \"issue1936Place\");");
}

#[test]
fn flow_counts_only_objects_on_a_following_motion_path() {
    let mut c = Core::new();
    ok(&mut c, "source flowObjects; polyCube -n issue1936FlowCube; select -r issue1936FlowCube;");
    assert_eq!(num(&mut c, "flowObjects(2, 5, 2, 1, 0, 2, 2, 2);"), 0);
    assert_eq!(num(&mut c, "flowObject(\"issue1936FlowCube\", 2, 5, 2, 1, 0, 2, 2, 2);"), 0);
}

#[test]
fn the_humanoid_ik_layout_walks_every_slot() {
    let mut c = Core::new();
    ok(&mut c, "source genericHIKLayout; global proc issue1936Slot(string $name) { optionVar -stringValue issue1936LastSlot $name; }");
    assert!(text(&mut c, "hikNiceLabel(\"LeafLeftUpLegRoll1\");").contains("Roll1"));
    ok(&mut c, "genericHIKLayout(\"issue1936Slot\");");
    assert_eq!(text(&mut c, "optionVar -q issue1936LastSlot;"), "RightInFootExtraFinger");
}

#[test]
fn the_active_nucleus_is_remembered_even_without_a_nucleus_node() {
    let mut c = Core::new();
    ok(&mut c, "source getActiveNucleusNode;");
    assert_eq!(text(&mut c, "getActiveNucleusNode(1, 0);"), "");
    ok(&mut c, "setActiveNucleusNode(\"issue1936Nucleus\");");
    assert_eq!(text(&mut c, "global string $gActiveNucleusNode; $gActiveNucleusNode;"), "issue1936Nucleus");
    assert_eq!(text(&mut c, "getActiveNucleusNode(0, 0);"), "");
}

#[test]
fn action_characters_come_from_the_selection_before_the_current_ones() {
    let mut c = Core::new();
    ok(&mut c, "source getCharactersForAction; polyCube -n issue1936CharCube; character -n issue1936Hero issue1936CharCube.tx;");
    ok(&mut c, "select -r issue1936Hero;");
    assert_eq!(ok(&mut c, "getCharactersForAction();"), serde_json::json!(["issue1936Hero"]));
    assert_eq!(ok(&mut c, "getHighlightedCharacters(\"noSuchEditor\");"), serde_json::json!([]));
    ok(&mut c, "select -r issue1936CharCube;");
    assert!(
        ok(&mut c, "getCharactersForAction();")
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v == "issue1936Hero"))
    );
}

#[test]
fn collision_objects_need_the_index_attribute_and_report_an_empty_hit() {
    let mut c = Core::new();
    ok(&mut c, "source getCollisionObjects; polyCube -n issue1936Particle;");
    assert!(err(&mut c, "getCollisionObjects(\"issue1936Particle\");").contains("collisionGeometryIndex"));
    ok(&mut c, "addAttr -longName collisionGeometryIndex -attributeType doubleArray issue1936Particle;");
    ok(&mut c, "setAttr \"issue1936Particle.collisionGeometryIndex\" -type \"doubleArray\" 1 -1;");
    assert_eq!(ok(&mut c, "getCollisionObjects(\"issue1936Particle\");"), serde_json::json!([""]));
    assert!(!err(&mut c, "getCollisionObjectPath(\"issue1936ParticleShape\", 0, 0);").is_empty());
}

#[test]
fn render_pass_presets_list_and_name_their_nodes() {
    let mut c = Core::new();
    ok(&mut c, "source getRenderPassPresets;");
    let presets = ok(&mut c, "getRenderPassPresets();");
    let list = presets.as_array().expect("a list");
    assert!(list.len() >= 40, "{} presets", list.len());
    assert!(list.iter().any(|v| v == "Beauty"));
    assert_eq!(text(&mut c, "renderPassDefaultName(\"Beauty\", \"fallback\");"), "beauty");
    assert_eq!(text(&mut c, "renderPassDefaultName(\"Ambient Occlusion\", \"fallback\");"), "AO");
    assert_eq!(text(&mut c, "renderPassDefaultName(\"Custom Depth\", \"fallback\");"), "customDepth");
    for (label, node) in [
        ("Incandescence Camera Normal", "incidenceCN"),
        ("Incandescence Camera Normal Material", "incidenceCNMat"),
        ("Normal Camera", "normalCam"),
        ("Normal Camera Material", "normalCamMaterial"),
        ("Normal Object", "normalObj"),
        ("Normal Object Material", "normalObjMaterial"),
        ("Normal World", "normalWorld"),
        ("Normal World Material", "normalWorldMaterial"),
    ] {
        assert_eq!(text(&mut c, &format!("renderPassDefaultName(\"{label}\", \"fallback\");")), node, "{label}");
    }
    assert_eq!(text(&mut c, "renderPassDefaultName(\"Not A Pass\", \"fallback\");"), "fallback");
    let first = list[0].as_str().unwrap();
    assert_ne!(text(&mut c, &format!("renderPassDefaultName(\"{first}\", \"fallback\");")), "");
}

#[test]
fn the_image_size_dialog_writes_the_choice() {
    let mut c = Core::new();
    ok(&mut c, "source glImageSizeWin;");
    ok(&mut c, "global string $gImageFormatData[]; $gImageFormatData = {\"400 300 1 1\", \"1600 900 1 1\"};");
    assert_eq!(num(&mut c, "glImageSizeWin();"), 1);
    assert!(flag(&mut c, "window -exists glImageSizeWin;"));
    assert_eq!(num(&mut c, "textScrollList -q -numberOfItems xNtList;"), 2);
    assert_eq!(ok(&mut c, "textScrollList -q -allItems xNtList;"), serde_json::json!(["400 300 1 1", "1600 900 1 1"]));
    ok(&mut c, "textScrollList -edit -selectIndexedItem 2 xNtList; okayRS(\"glImageSizeWin\");");
    assert_eq!(text(&mut c, "optionVar -q glImageSizeWinResolution;"), "1600 900 1 1");
    ok(&mut c, "deleteUI -window glImageSizeWin;");
}

#[test]
fn gpu_cache_options_keep_their_values_and_assemble_the_command() {
    let mut c = Core::new();
    ok(&mut c, "source gpuCacheOptions; workspace -fileRule \"alembicCache\" \"cache/alembic\"; polyCube -n issue1936CacheMesh; select -r issue1936CacheMesh;");
    ok(&mut c, "gpuCacheOptions(\"initialize\", \"UI\");");
    assert_eq!(num(&mut c, "optionVar -q gpuCachefileDistributionOptionUI;"), 1);
    assert_eq!(num(&mut c, "optionVar -q gpuCachedeleteOriginalGeometryOptionUI;"), 1);
    assert!(text(&mut c, "optionVar -q gpuCachecacheDirectoryOptionUI;").len() > 0);
    assert!(text(&mut c, "optionVar -q gpuCachecacheNameOptionUI;").contains("issue1936CacheMesh"));
    let command = text(&mut c, "gpuCacheOptions(\"assembleCommand\", \"UI\");");
    assert!(command.starts_with("gpuCache -directory"), "{command}");
    assert!(command.contains("-delete"), "{command}");
    // The dialog controls load and save their values.
    ok(&mut c, "window issue1936GpuWin; columnLayout issue1936GpuColumn; gpuCacheOptions(\"createUI\", \"UI\");");
    assert!(flag(&mut c, "control -q -exists gpuCachecacheDirectoryUI;"));
    ok(&mut c, "textField -edit -text \"/tmp/cache\" gpuCachecacheDirectoryUI; gpuCacheOptions(\"save\", \"UI\");");
    assert_eq!(text(&mut c, "optionVar -q gpuCachecacheDirectoryOptionUI;"), "/tmp/cache");
    ok(&mut c, "gpuCacheOptions(\"load\", \"UI\");");
    assert!(text(&mut c, "textField -q -text gpuCachecacheDirectoryUI;").len() > 0);
    // The folder browser has no display here, so the field keeps its text.
    let before = text(&mut c, "textField -q -text gpuCachecacheDirectoryUI;");
    ok(&mut c, "selectLocationForTextField(\"gpuCachecacheDirectoryUI\", \"/tmp\");");
    assert_eq!(text(&mut c, "textField -q -text gpuCachecacheDirectoryUI;"), before);
    ok(&mut c, "deleteUI -window issue1936GpuWin;");
}

#[test]
fn particle_attributes_are_hidden_when_they_exist() {
    let mut c = Core::new();
    ok(&mut c, "source hideParticleAttrs; createNode transform -n issue1936Base;");
    ok(&mut c, "addAttr -longName lifespanMode -attributeType long issue1936Base; addAttr -longName conserve -attributeType double issue1936Base;");
    ok(&mut c, "hideParticleAttrs(\"issue1936Base\");");
    assert_eq!(ok(&mut c, "getAttr -keyable issue1936Base.lifespanMode;"), serde_json::json!(false));
    assert_eq!(ok(&mut c, "getAttr -keyable issue1936Base.conserve;"), serde_json::json!(false));
    // The scene-wide call visits the nBase nodes, and a node without the attributes is left alone.
    ok(&mut c, "hideAllParticleAttrs(); hideParticleAttrs(\"issue1936Base\");");
}
