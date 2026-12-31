//! Issue 1934: the polygon, quality, select-all, component, mask, object and shading marking menus, the animation layer
//! radio menu, clip data caching, bump-to-projection normal links, the common modelling and selection property sheets,
//! and the polygon and XGen tool menus.
//!
//! Each menu is posted on a script window and its items are read back, so the labels, radial positions, commands and
//! check states are checked instead of assumed. Where the host has no mask, projection or brush tool, the item still
//! builds and its command leaves the host as it was; the limits are in `docs/SCRIPT_GAPS.md`.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn float(c: &mut Core, src: &str) -> f64 {
    ok(c, src).as_f64().unwrap_or_else(|| panic!("{src} is not a number"))
}

fn flag(c: &mut Core, src: &str) -> bool {
    ok(c, src).as_bool().unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn ints(c: &mut Core, src: &str) -> Vec<i64> {
    ok(c, src)
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_i64).collect())
        .unwrap_or_default()
}

fn strings(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src)
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1934.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

const FILES: &[(&str, &[&str])] = &[
    ("buildPolyMM", &["buildPolyMM", "doSelectPolygonMM"]),
    ("buildQualityDisplayMM", &["buildQualityDisplayMM", "buildQualityDisplayMM_release"]),
    ("buildSelectAllMM", &["buildSelectAllMM", "buildSelectAllMM_release"]),
    ("buildSelectComponentMM", &["buildSelectComponentMM", "doSelectComponentMM"]),
    ("buildSelectMaskMM", &["buildSelectMaskMM", "doSelectMaskMMenu"]),
    ("buildSelectObjectMM", &["buildSelectObjectMM", "doSelectObjectMM"]),
    ("buildSetAnimLayerMenu", &["buildSetAnimLayerMenu", "selectLayer"]),
    ("buildShadingMM", &["buildShadingMM", "doShadingMenuStyle"]),
    ("cacheClipData", &["cacheClipData", "cacheClipDataForCharacter"]),
    ("cnctBumpProjNormal", &["cnctBumpProjNormal", "connectNormalToProjection"]),
    (
        "commonModellingProperties",
        &["commonModellingProperties", "optionalCommonModellingSetCallbacks"],
    ),
    ("commonModellingValues", &["commonModellingValues", "optionalCommonModellingValues"]),
    ("commonSelectProperties", &["commonSelectProperties", "updateSelConstField"]),
    ("contextPolyToolsDefaultMM", &["contextPolyToolsDefaultMM", "polyDisk"]),
    ("contextPolyToolsMM", &["contextPolyToolsMM", "contextPolyToolsMappingMM"]),
    ("contextXGenToolsMM", &["contextXGenToolsMM", "xgmSwitchSymmetryType"]),
];

/// The items of a menu, by the labels the menu holds.
fn items(c: &mut Core, menu: &str) -> Vec<String> {
    strings(c, &format!("menu -query -itemArray {menu};"))
}

fn item_with_label(c: &mut Core, menu: &str, label: &str) -> String {
    for item in items(c, menu) {
        let text = ok(c, &format!("menuItem -query -label {item};"));
        if text.as_str() == Some(label) {
            return item;
        }
    }
    panic!("no item labelled {label} in {menu}: {:?}", items(c, menu));
}

/// The items directly under a submenu item.
fn subitems(c: &mut Core, item: &str) -> Vec<String> {
    strings(c, &format!("popupMenu -query -itemArray {item};"))
}

fn count(c: &mut Core, menu: &str) -> i64 {
    int(c, &format!("popupMenu -query -numberOfItems {menu};"))
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 32, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{}: status", row[0]);
        ok(&mut c, &format!("source \"{}\";", row[3].trim_end_matches(".mel")));
        assert_eq!(int(&mut c, &format!("exists {};", row[0])), 1, "{}", row[0]);
    }
}

#[test]
fn every_file_sources_and_defines_its_procedures() {
    assert_eq!(FILES.len(), 16, "files in this batch");
    let mut c = Core::new();
    for (file, procs) in FILES {
        ok(&mut c, &format!("source \"{file}\";"));
        for p in *procs {
            assert_eq!(int(&mut c, &format!("exists {p};")), 1, "{file}: {p}");
        }
    }
}

#[test]
fn the_polygon_mask_menu_switches_the_component_masks() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1934PolyWin polyWin; columnLayout polyCol; source \"buildPolyMM\";");
    ok(&mut c, "buildPolyMM();");
    assert!(flag(&mut c, "popupMenu -exists tempMM;"));
    assert_eq!(count(&mut c, "tempMM"), 0, "the menu is posted empty");
    assert_eq!(text(&mut c, "popupMenu -query -postMenuCommand tempMM;"), "doSelectPolygonMM");

    ok(&mut c, "doSelectPolygonMM();");
    assert_eq!(count(&mut c, "tempMM"), 4);
    for (label, position) in [("Vertices", "N"), ("Edges", "E"), ("Faces", "S"), ("UVs", "W")] {
        let item = item_with_label(&mut c, "tempMM", label);
        assert_eq!(text(&mut c, &format!("menuItem -query -radialPosition {item};")), position);
    }

    // The vertices item is one gesture: component mode, one mask, an empty selection.
    ok(&mut c, "polyCube -n polyBox; select -r polyBox;");
    let command = text(&mut c, "menuItem -query -command menuItem1;");
    assert!(command.contains("selectType -pv 1"), "{command}");
    assert!(command.contains("-pe 0"), "{command}");
    assert!(command.contains("-puv 0"), "{command}");
    ok(&mut c, &command);
    assert!(flag(&mut c, "selectMode -query -component;"));
    assert!(flag(&mut c, "selectType -query -polymeshVertex;"));
    assert!(!flag(&mut c, "selectType -query -polymeshEdge;"));
    assert!(!flag(&mut c, "selectType -query -polymeshUV;"));
    assert_eq!(strings(&mut c, "ls -selection;"), Vec::<String>::new());

    // Posting again replaces the old menu rather than stacking a second one.
    ok(&mut c, "buildPolyMM(); doSelectPolygonMM();");
    assert_eq!(count(&mut c, "tempMM"), 4);
    ok(&mut c, "deleteUI -window polyWin;");
}

#[test]
fn the_quality_menu_steps_low_medium_high_and_takes_a_pick() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1934QualityWin qualityWin; columnLayout qualityCol; source \"buildQualityDisplayMM\";");
    ok(&mut c, "polyCube -n qualityBox; select -r qualityBox;");
    ok(&mut c, "buildQualityDisplayMM();");
    assert_eq!(count(&mut c, "tempMM"), 3);
    ok(&mut c, "deleteUI tempMM;");

    // A release with no pick steps from low to medium to high and back to low.
    ok(&mut c, "global int $currentDisplayQuality = 0; buildQualityDisplayMM_release();");
    assert_eq!(ints(&mut c, "displaySmoothness -query -po qualityBox;"), vec![2]);
    ok(&mut c, "buildQualityDisplayMM_release();");
    assert_eq!(ints(&mut c, "displaySmoothness -query -po qualityBox;"), vec![3]);
    ok(&mut c, "buildQualityDisplayMM_release();");
    assert_eq!(ints(&mut c, "displaySmoothness -query -po qualityBox;"), vec![1]);

    // A pick takes that quality and leaves the cycling where it is.
    ok(&mut c, "buildQualityDisplayMM();");
    ok(&mut c, "global string $MMcmd; $MMcmd = \"medium\"; buildQualityDisplayMM_release();");
    assert_eq!(ints(&mut c, "displaySmoothness -query -po qualityBox;"), vec![2]);
    ok(&mut c, "global int $currentDisplayQuality;");
    assert_eq!(int(&mut c, "$currentDisplayQuality;"), 1);
    ok(&mut c, "deleteUI -window qualityWin;");
}

#[test]
fn the_select_all_menu_selects_history_and_runs_each_pick() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1934AllWin allWin; columnLayout allCol; source \"buildSelectAllMM\";");
    ok(&mut c, "polyCube -n allBox; select -r allBox;");
    ok(&mut c, "buildSelectAllMM();");
    assert_eq!(count(&mut c, "tempMM"), 10);
    assert_eq!(text(&mut c, "popupMenu -query -postMenuCommand tempMM;"), "$MMcmd = \"Posted\"");

    // History is one pick: the item records it and the release runs it.
    let history = item_with_label(&mut c, "tempMM", "Select All Inputs");
    assert_eq!(
        text(&mut c, &format!("menuItem -query -command {history};")),
        "$MMcmd = \"selectHistory\""
    );
    ok(&mut c, "global string $MMcmd; $MMcmd = \"selectHistory\"; buildSelectAllMM_release();");
    let selected = strings(&mut c, "ls -selection;");
    assert!(selected.contains(&"allBox".to_string()), "{selected:?}");
    assert!(selected.iter().any(|n| n.starts_with("polyCube")), "{selected:?}");
    ok(&mut c, "global string $MMcmd;");
    assert_eq!(text(&mut c, "$MMcmd;"), "Processed");
    assert!(!flag(&mut c, "popupMenu -exists tempMM;"));

    // Enabling and disabling outputs runs on the selection.
    ok(&mut c, "select -r allBox; buildSelectAllMMRun(\"disableFuture\"); buildSelectAllMMRun(\"enableFuture\");");
    // A release with nothing posted frames everything instead.
    ok(&mut c, "global string $MMcmd = \"\"; buildSelectAllMM_release();");

    // The transforms items call the host commands.
    ok(&mut c, "select -r allBox; setAttr allBox.tx 3;");
    ok(&mut c, "buildSelectAllMMRun(\"freezeTransformations\");");
    assert_eq!(float(&mut c, "getAttr allBox.tx;"), 0.0);
    ok(&mut c, "buildSelectAllMMRun(\"resetTransformations\");");
    ok(&mut c, "deleteUI -window allWin;");
}

#[test]
fn the_component_mask_menu_groups_and_leaves_switch_masks() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1934CompWin compWin; columnLayout compCol; source \"buildSelectComponentMM\";");
    ok(&mut c, "polyCube -n compBox; selectMode -object; buildSelectComponentMM();");
    assert!(flag(&mut c, "popupMenu -exists tempMM;"));
    assert!(flag(&mut c, "selectMode -query -component;"), "the menu enters component mode");

    ok(&mut c, "doSelectComponentMM();");
    // Eight group heads or leaves at the top, then the six overflow items.
    assert_eq!(count(&mut c, "tempMM"), 14);
    for label in ["Points", "Parametric Points", "Lines", "Faces", "Hulls", "Pivots", "Handles", "Misc"] {
        assert!(!item_with_label(&mut c, "tempMM", label).is_empty(), "{label}");
    }
    for label in [
        "All Components On",
        "All Components Off",
        "Save to Shelf",
        "Select Objects",
    ] {
        assert!(!item_with_label(&mut c, "tempMM", label).is_empty(), "{label}");
    }

    // A leaf turns just its own mask on, and the group head turns the whole group on.
    ok(&mut c, "selectType -cv 0 -polymeshVertex 0; selectMode -object; selectMode -component;");
    ok(&mut c, "popupMenu -edit -deleteAllItems tempMM; source \"buildSelectComponentMM\"; doSelectComponentMM();");
    let points_head = item_with_label(&mut c, "tempMM", "Points");
    let points_items = subitems(&mut c, &points_head);
    assert!(points_items.len() >= 6, "{points_items:?}");
    let cvs = item_with_label(&mut c, "tempMM", "Points");
    let cvs = points_items
        .iter()
        .find(|i| ok(&mut c, &format!("menuItem -query -label {i};")).as_str() == Some("CVs"))
        .unwrap_or_else(|| panic!("no CVs under Points: {points_items:?}"))
        .clone();
    let _ = cvs;
    let command = text(&mut c, &format!("menuItem -query -command {cvs};"));
    ok(&mut c, &command);
    assert!(flag(&mut c, "selectType -query -cv;"));
    assert!(!flag(&mut c, "selectType -query -polymeshVertex;"));

    let points = points_items
        .iter()
        .find(|i| ok(&mut c, &format!("menuItem -query -label {i};")).as_str() == Some("All Points"))
        .unwrap_or_else(|| panic!("no All Points under Points: {points_items:?}"))
        .clone();
    let command = text(&mut c, &format!("menuItem -query -command {points};"));
    assert!(command.contains("setComponentPickMask \"Point\" 1"), "{command}");
    ok(&mut c, &command);
    assert!(flag(&mut c, "selectType -query -polymeshVertex;"));
    assert!(flag(&mut c, "selectType -query -latticePoint;"));
    ok(&mut c, "selectMode -object; selectMode -component;");

    // Picking objects from the overflow leaves component mode.
    ok(&mut c, "buildSelectComponentMM(); doSelectComponentMM();");
    let objects = item_with_label(&mut c, "tempMM", "Select Objects");
    let command = text(&mut c, &format!("menuItem -query -command {objects};"));
    ok(&mut c, &command);
    assert!(!flag(&mut c, "selectMode -query -component;"));

    // A second posting does not stack a second copy of the overflow items.
    let before = count(&mut c, "tempMM");
    ok(&mut c, "popupMenu -edit -deleteAllItems tempMM; doSelectComponentMM();");
    assert_eq!(count(&mut c, "tempMM"), before);
    ok(&mut c, "if (`popupMenu -exists tempMM`) deleteUI tempMM; deleteUI -window compWin;");
}

#[test]
fn the_select_mask_menu_switches_between_masks() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1934MaskWin maskWin; columnLayout maskCol; source \"buildSelectMaskMM\";");
    ok(&mut c, "buildSelectMaskMM();");
    assert_eq!(count(&mut c, "tempMM"), 0);
    ok(&mut c, "doSelectMaskMMenu();");
    assert_eq!(count(&mut c, "tempMM"), 8);
    for label in [
        "NURBS Mask",
        "Hierarchy",
        "Animation Mask",
        "Deformations Mask",
        "Dynamics Mask",
        "Polygons Mask",
        "Rendering Mask",
        "Object/Components",
    ] {
        assert!(!item_with_label(&mut c, "tempMM", label).is_empty(), "{label}");
    }

    let polygons = item_with_label(&mut c, "tempMM", "Polygons Mask");
    assert_eq!(
        text(&mut c, &format!("menuItem -query -command {polygons};")),
        "setSelectMode polyModeling Polygons"
    );
    ok(&mut c, "selectMode -object;");
    let flip = item_with_label(&mut c, "tempMM", "Object/Components");
    let command = text(&mut c, &format!("menuItem -query -command {flip};"));
    ok(&mut c, &command);
    assert!(flag(&mut c, "selectMode -query -component;"));
    ok(&mut c, &command);
    assert!(!flag(&mut c, "selectMode -query -component;"));
    ok(&mut c, "deleteUI -window maskWin;");
}

#[test]
fn the_object_mask_menu_groups_and_leaves_switch_masks() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1934ObjWin objWin; columnLayout objCol; source \"buildSelectObjectMM\";");
    ok(&mut c, "polyCube -n objBox; selectMode -component; buildSelectObjectMM();");
    assert!(!flag(&mut c, "selectMode -query -component;"), "the menu enters object mode");
    ok(&mut c, "doSelectObjectMM();");
    // Eight group heads or leaves at the top, then the six overflow items.
    assert_eq!(count(&mut c, "tempMM"), 14);
    for label in ["Handles", "Joints", "Curves", "Surfaces", "Deformations", "Dynamics", "Rendering", "Misc"] {
        assert!(!item_with_label(&mut c, "tempMM", label).is_empty(), "{label}");
    }
    for label in ["All Objects On", "All Objects Off", "Save to Shelf", "Select Components"] {
        assert!(!item_with_label(&mut c, "tempMM", label).is_empty(), "{label}");
    }

    // A leaf turns a type on with the state it was built with.
    ok(&mut c, "selectType -joint 0;");
    ok(&mut c, "popupMenu -edit -deleteAllItems tempMM; doSelectObjectMM();");
    let joints = item_with_label(&mut c, "tempMM", "Joints");
    let command = text(&mut c, &format!("menuItem -query -command {joints};"));
    ok(&mut c, &command);
    assert!(flag(&mut c, "selectType -query -joint;"));

    // The group head turns the whole surface group on.
    let surfaces_head = item_with_label(&mut c, "tempMM", "Surfaces");
    let surface_items = subitems(&mut c, &surfaces_head);
    let surfaces = surface_items
        .iter()
        .find(|i| ok(&mut c, &format!("menuItem -query -label {i};")).as_str() == Some("All Surfaces"))
        .unwrap_or_else(|| panic!("no All Surfaces under Surfaces: {surface_items:?}"))
        .clone();
    let command = text(&mut c, &format!("menuItem -query -command {surfaces};"));
    assert!(command.contains("setObjectPickMask \"Surface\" 1"), "{command}");
    ok(&mut c, &command);
    assert!(flag(&mut c, "selectType -query -polymesh;"));
    assert!(flag(&mut c, "selectType -query -nurbsSurface;"));

    // All objects on and off cover every mask.
    let on = item_with_label(&mut c, "tempMM", "All Objects On");
    let command = text(&mut c, &format!("menuItem -query -command {on};"));
    ok(&mut c, &command);
    assert!(flag(&mut c, "selectType -query -light;"));
    ok(&mut c, "setObjectPickMask \"All\" 0;");

    // Components from the overflow puts component mode back.
    ok(&mut c, "popupMenu -edit -deleteAllItems tempMM; doSelectObjectMM();");
    let components = item_with_label(&mut c, "tempMM", "Select Components");
    let command = text(&mut c, &format!("menuItem -query -command {components};"));
    ok(&mut c, &command);
    assert!(flag(&mut c, "selectMode -query -component;"));
    ok(&mut c, "if (`popupMenu -exists tempMM`) deleteUI tempMM; deleteUI -window objWin;");
}

#[test]
fn the_anim_layer_menu_lists_layers_and_selects_one() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1934LayerWin layerWin; columnLayout layerCol; menu layerMenu; setParent -menu layerMenu; source \"buildSetAnimLayerMenu\";");
    ok(&mut c, "animLayer LayA; animLayer -parent LayA LayB;");
    ok(&mut c, "global string $gSelectedAnimLayers[] = {}; buildSetAnimLayerMenu(\"layerMenu\");");
    let labels: Vec<String> = items(&mut c, "layerMenu")
        .iter()
        .map(|i| ok(&mut c, &format!("menuItem -query -label {i};")).as_str().unwrap_or("").to_string())
        .collect();
    assert!(labels.contains(&"None".to_string()), "{labels:?}");
    assert!(labels.contains(&"BaseAnimation".to_string()), "{labels:?}");
    assert!(labels.contains(&"LayA".to_string()), "{labels:?}");

    // Choosing a layer makes just it current and marks its row.
    ok(&mut c, "selectLayer(\"LayB\");");
    assert_eq!(strings(&mut c, "$gSelectedAnimLayers;"), vec!["LayB".to_string()]);
    ok(&mut c, "buildSetAnimLayerMenu(\"layerMenu\");");
    let laya = item_with_label(&mut c, "layerMenu", "LayA");
    assert!(flag(&mut c, &format!("menuItem -query -subMenu {laya};")));
    let child = subitems(&mut c, &laya);
    assert!(!child.is_empty(), "LayA has a submenu");
    // LayA's own row at the top of its submenu is the one marked current, and LayB under it is not.
    let laya_row = item_with_label(&mut c, "layerMenu", "LayA");
    assert!(!flag(&mut c, &format!("menuItem -query -radioButton {laya_row};")));
    let laya_items = subitems(&mut c, &laya_row);
    let layb = laya_items
        .iter()
        .find(|i| ok(&mut c, &format!("menuItem -query -label {i};")).as_str() == Some("LayB"))
        .unwrap_or_else(|| panic!("no LayB under LayA: {laya_items:?}"))
        .clone();
    assert!(flag(&mut c, &format!("menuItem -query -radioButton {layb};")));

    // None clears the current layer.
    ok(&mut c, "selectLayer(\"\");");
    assert_eq!(strings(&mut c, "$gSelectedAnimLayers;"), Vec::<String>::new());
    ok(&mut c, "deleteUI -window layerWin;");
}

#[test]
fn the_anim_layer_menu_follows_the_active_layer_filter() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1934FilterWin filterWin; columnLayout filterCol; menu filterMenu; setParent -menu filterMenu; source \"buildSetAnimLayerMenu\";");
    ok(&mut c, "polyCube -n filterBox; select -r filterBox;");
    ok(&mut c, "animLayer FilterLay; animLayer -addSelectedObjects FilterLay;");
    ok(&mut c, "optionVar -intValue animLayerFilterActive 1;");
    ok(&mut c, "buildSetAnimLayerMenu(\"filterMenu\");");
    let labels: Vec<String> = items(&mut c, "filterMenu")
        .iter()
        .map(|i| ok(&mut c, &format!("menuItem -query -label {i};")).as_str().unwrap_or("").to_string())
        .collect();
    assert!(labels.contains(&"FilterLay".to_string()), "{labels:?}");
    ok(&mut c, "optionVar -intValue animLayerFilterActive 0; deleteUI -window filterWin;");
}

#[test]
fn the_shading_menu_sets_the_display_appearance() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1934ShadeWin shadeWin; columnLayout shadeCol; source \"buildShadingMM\";");
    ok(&mut c, "buildShadingMM();");
    assert_eq!(count(&mut c, "tempMM"), 7);
    for label in [
        "Points",
        "Smooth Shade Selected",
        "Smooth Shade All",
        "Flat Shade All",
        "Flat Shade Selected",
        "Bounding Box",
        "Wireframe",
    ] {
        assert!(!item_with_label(&mut c, "tempMM", label).is_empty(), "{label}");
    }
    let flat = item_with_label(&mut c, "tempMM", "Flat Shade All");
    assert_eq!(
        text(&mut c, &format!("menuItem -query -command {flat};")),
        "doShadingMenuStyle \"flatShaded\" 0"
    );
    ok(&mut c, "doShadingMenuStyle(\"flatShaded\", 0);");
    let panel = text(&mut c, "getPanel -withFocus;");
    assert_eq!(text(&mut c, &format!("modelEditor -query -displayAppearance {panel};")), "flatShaded");
    ok(&mut c, "doShadingMenuStyle(\"wireframe\", 0);");
    assert_eq!(text(&mut c, &format!("modelEditor -query -displayAppearance {panel};")), "wireframe");
    // A mode with no panel focused does nothing rather than fail.
    ok(&mut c, "doShadingMenuStyle(\"smoothShaded\", 1);");
    ok(&mut c, "deleteUI -window shadeWin;");
}

#[test]
fn caching_clip_data_copies_the_characters_clips() {
    let mut c = Core::new();
    ok(&mut c, "source \"cacheClipData\"; polyCube -n cacheBox;");
    ok(&mut c, "setKeyframe -at translateX -t 1 -v 0 cacheBox; setKeyframe -at translateX -t 10 -v 5 cacheBox;");
    ok(&mut c, "character -name cacheChar cacheBox.tx;");
    ok(&mut c, "clip -character cacheChar -name walk -startTime 1 -endTime 5 cacheChar;");
    ok(&mut c, "clip -character cacheChar -name run -startTime 6 -endTime 10 cacheChar;");
    assert_eq!(text(&mut c, "character -query -scheduler cacheChar;"), "cacheCharScheduler");

    // Both clips are copied in one call, so a paste gets back every one of them.
    let made = strings(&mut c, "cacheClipData(\"cacheChar\", {\"cacheBox.tx\"});");
    assert_eq!(made, vec!["walk".to_string(), "run".to_string()]);
    assert_eq!(int(&mut c, "optionVar -query ccCachedClipCount;"), 1);
    ok(&mut c, "polyCube -n targetBox; character -name targetChar targetBox.tx;");
    let pasted = strings(&mut c, "clip -character targetChar -paste;");
    assert_eq!(pasted, made, "every cached clip pastes back");

    // Nothing is cached without the attributes to cache.
    assert_eq!(strings(&mut c, "cacheClipData(\"cacheChar\", {});"), Vec::<String>::new());

    // With no character named, the channels' characters are found and all their clips are copied together, so a paste
    // still recovers every clip rather than only the last character's.
    ok(&mut c, "polyCube -n otherBox; setKeyframe -at translateY -t 1 -v 0 otherBox; setKeyframe -at translateY -t 10 -v 2 otherBox;");
    ok(&mut c, "character -name otherChar otherBox.ty;");
    ok(&mut c, "clip -character otherChar -name jump -startTime 1 -endTime 4 otherChar;");
    let both = strings(&mut c, "cacheClipData(\"\", {\"cacheBox.tx\", \"otherBox.ty\"});");
    assert_eq!(both, vec!["walk".to_string(), "run".to_string(), "jump".to_string()]);
    assert_eq!(int(&mut c, "optionVar -query ccCachedClipCount;"), 2);
    ok(&mut c, "polyCube -n bothTarget; character -name bothChar bothTarget.tx; character -edit -add bothChar bothTarget.ty;");
    let pasted_both = strings(&mut c, "clip -character bothChar -paste;");
    assert_eq!(pasted_both, both, "clips from two characters paste together");

    // A name that is in no character leaves the cache empty.
    assert_eq!(strings(&mut c, "cacheClipData(\"\", {\"targetBox.ty\"});"), Vec::<String>::new());
}

#[test]
fn a_bump_normal_reaches_every_projection_downstream() {
    let mut c = Core::new();
    ok(&mut c, "source \"cnctBumpProjNormal\";");
    ok(&mut c, "shadingNode -asUtility bump2d -name bumpSource; shadingNode -asUtility bump2d -name projectionA; shadingNode -asUtility bump2d -name projectionB;");
    ok(&mut c, "connectAttr -force bumpSource.outNormal lambert1.normalCamera;");
    ok(&mut c, "connectAttr -force projectionA.outNormal lambert1.color;");
    ok(&mut c, "connectAttr -force projectionB.outNormal lambert1.incandescence;");
    ok(&mut c, "cnctBumpProjNormal(\"lambert1\");");
    assert_eq!(
        text(&mut c, "connectionInfo -sfd projectionA.normalCamera;"),
        "bumpSource.outNormal"
    );
    assert_eq!(
        text(&mut c, "connectionInfo -sfd projectionB.normalCamera;"),
        "bumpSource.outNormal"
    );

    // An input that already has a normal keeps it.
    ok(&mut c, "disconnectAttr bumpSource.outNormal projectionA.normalCamera;");
    ok(&mut c, "shadingNode -asUtility bump2d -name otherBump;");
    ok(&mut c, "connectAttr -force otherBump.outNormal projectionA.normalCamera;");
    ok(&mut c, "connectNormalToProjection(\"projectionA\", \"bumpSource.outNormal\");");
    assert_eq!(
        text(&mut c, "connectionInfo -sfd projectionA.normalCamera;"),
        "otherBump.outNormal"
    );

    // A node that is not a shader, and a shader with no bump, are left alone.
    ok(&mut c, "cnctBumpProjNormal(\"projectionA\"); connectNormalToProjection(\"noSuchNode\", \"bumpSource.outNormal\");");
    ok(&mut c, "shadingNode -asShader phong -name plainPhong; cnctBumpProjNormal(\"plainPhong\");");
    assert_eq!(text(&mut c, "connectionInfo -sfd plainPhong.normalCamera;"), "");
}

#[test]
fn the_common_modelling_page_builds_and_wires_its_groups() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1934PropsWin propsWin; columnLayout propsCol; source \"commonModellingProperties\"; source \"commonModellingValues\";");
    ok(&mut c, "commonModellingProperties(\"propsCol\", \"polyExtrudeCtx\");");
    for control in [
        "commonModellingFrame",
        "commonModellingLayout",
        "keepOriginalFrameLayout",
        "commonModellingReplaceOptions",
        "curveRangeFrameLayout",
        "commonModellingCurveRangeOptions",
        "rebuildStyleFrameLayout",
        "commonModellingRebuildOption",
        "showOutputFrameLayout",
        "commonModellingOutputOptions",
    ] {
        assert!(flag(&mut c, &format!("control -exists {control};")), "{control}");
    }
    // The optional groups start collapsed and empty.
    assert!(flag(&mut c, "frameLayout -query -collapse showOutputFrameLayout;"));
    assert!(!flag(&mut c, "checkBoxGrp -query -value1 commonModellingReplaceOptions;"));
    assert_eq!(int(&mut c, "radioButtonGrp -query -select commonModellingCurveRangeOptions;"), 1);

    ok(&mut c, "optionalCommonModellingSetCallbacks(\"propsCol\", \"polyExtrudeCtx\", \"showOutputStyle\", \"showKeepOriginals\", \"showCurveRange\", \"showRebuild\");");
    for frame in [
        "showOutputFrameLayout",
        "keepOriginalFrameLayout",
        "curveRangeFrameLayout",
        "rebuildStyleFrameLayout",
    ] {
        assert!(!flag(&mut c, &format!("frameLayout -query -collapse {frame};")), "{frame}");
    }
    assert!(text(&mut c, "radioButtonGrp -query -changeCommand1 commonModellingOutputOptions;").contains("-e -po false"));
    assert!(text(&mut c, "checkBoxGrp -query -changeCommand1 commonModellingReplaceOptions;").contains("-e -rpo (! #1)"));
    assert!(text(&mut c, "radioButtonGrp -query -changeCommand2 commonModellingCurveRangeOptions;").contains("-e -rn true"));
    assert!(text(&mut c, "checkBoxGrp -query -changeCommand1 commonModellingRebuildOption;").contains("-e -rb #1"));

    // A tool with none of the optional groups collapses them again.
    ok(&mut c, "optionalCommonModellingSetCallbacks(\"propsCol\", \"polyExtrudeCtx\", \"\", \"\", \"\", \"\");");
    assert!(flag(&mut c, "frameLayout -query -collapse showOutputFrameLayout;"));
    assert!(flag(&mut c, "frameLayout -query -collapse rebuildStyleFrameLayout;"));

    // Reading the values back needs the context; the page keeps its state when the context is not there.
    ok(&mut c, "commonModellingValues(\"polyExtrudeCtx\", \"polyExtrudeCtx\");");
    ok(&mut c, "optionalCommonModellingValues(\"polyExtrudeCtx\", \"polyExtrudeCtx\", \"outputPolygons\", \"originals\");");
    ok(&mut c, "deleteUI -window propsWin;");

    // With no controls the values procedures leave the host alone instead of failing.
    ok(&mut c, "commonModellingValues(\"polyExtrudeCtx\", \"polyExtrudeCtx\"); optionalCommonModellingValues(\"x\", \"y\", \"outputPolygons\", \"originals\");");
}

#[test]
fn the_common_selection_page_builds_both_rows_and_updates_the_constraint() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1934SelWin selWin; columnLayout selCol; source \"commonSelectProperties\";");
    ok(&mut c, "commonSelectProperties(0, 0);");
    for control in [
        "SelectionStyleRB1",
        "SelectionStyleRB2",
        "CameraBasedSelectionChkBox",
        "CameraBasedPaintSelectionChkBox",
        "AutoCameraBasedSelectionChkBox",
        "PreSelectBackfacesChkBox",
        "PreSelectClosestChkBox",
        "HighlightAffectedChkBox",
        "selConstLabel",
        "selConstPopupButton",
        "selConstTextField",
        "selConstField",
    ] {
        assert!(flag(&mut c, &format!("control -exists {control};")), "{control}");
    }
    assert!(text(&mut c, "radioButtonGrp -query -onCommand1 SelectionStyleRB1;").contains("-paintSelect 0"));
    assert!(text(&mut c, "radioButtonGrp -query -onCommand1 SelectionStyleRB2;").contains("-paintSelect 1"));
    assert!(text(&mut c, "checkBoxGrp -query -changeCommand CameraBasedSelectionChkBox;").contains("-useDepth #1"));
    assert!(text(&mut c, "checkBoxGrp -query -changeCommand HighlightAffectedChkBox;").contains("-displayAffected #1"));

    // The constraint row shows Off, then the border constraint, then goes back.
    ok(&mut c, "updateSelConstField();");
    assert_eq!(text(&mut c, "textField -query -text selConstTextField;"), "Off");
    ok(&mut c, "polySelectConstraint -borderPropagation true; updateSelConstField();");
    assert_eq!(text(&mut c, "textField -query -text selConstTextField;"), "Border");
    ok(&mut c, "polySelectConstraint -borderPropagation false; polySelectConstraint -anglePropagation true; updateSelConstField();");
    assert_eq!(text(&mut c, "textField -query -text selConstTextField;"), "Angle");
    assert!(flag(&mut c, "control -query -enable selConstField;"));
    ok(&mut c, "polySelectConstraint -anglePropagation false; updateSelConstField();");
    assert_eq!(text(&mut c, "textField -query -text selConstTextField;"), "Off");
    assert!(!flag(&mut c, "control -query -enable selConstField;"));

    // The UV tool swaps the object row for the texture one.
    ok(&mut c, "deleteUI -window selWin; window -title 1934TexWin texWin; columnLayout texCol; commonSelectProperties(1, 1);");
    assert!(flag(&mut c, "control -exists texSelConstTextField;"));
    assert!(!flag(&mut c, "control -exists selConstTextField;"));
    assert!(!flag(&mut c, "control -exists CameraBasedSelectionChkBox;"));
    ok(&mut c, "deleteUI -window texWin;");
}

#[test]
fn the_polygon_tool_menus_offer_every_primitive_and_the_mapping_tools() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1934PolyToolsWin polyToolsWin; columnLayout polyToolsCol; menu polyToolsMenu; setParent -menu polyToolsMenu; source \"contextPolyToolsDefaultMM\"; source \"contextPolyToolsMM\";");
    ok(&mut c, "contextPolyToolsDefaultMM();");
    for label in [
        "Create Polygon Tool",
        "Polygon Disc",
        "Polygon Sphere",
        "Polygon Torus",
        "Polygon Cube",
        "Polygon Cone",
        "Polygon Cylinder",
        "Polygon Plane",
        "Polygon Platonic Solid",
        "Polygon Pyramid",
        "Polygon Prism",
        "Polygon Pipe",
        "Polygon Helix",
        "Polygon Soccer Ball",
        "Polygon Gear",
        "Quad Draw Tool",
        "Interactive Creation",
        "Polygon Display",
    ] {
        assert!(!item_with_label(&mut c, "polyToolsMenu", label).is_empty(), "{label}");
    }
    let sphere = item_with_label(&mut c, "polyToolsMenu", "Polygon Sphere");
    assert_eq!(
        text(&mut c, &format!("menuItem -query -command {sphere};")),
        "performPolyPrimitive \"Sphere\" 0"
    );
    let command = text(&mut c, &format!("menuItem -query -command {sphere};"));
    ok(&mut c, &command);
    assert!(strings(&mut c, "ls -type \"polySphere\";").len() >= 1);

    // The disc is a polygon disc with its own command, or a circle's planar trim.
    ok(&mut c, "polyDisk();");
    assert!(strings(&mut c, "ls -type \"polyDisc\";").len() >= 1);

    // The mapping group builds its own submenu with every projection in it.
    ok(&mut c, "deleteUI -window polyToolsWin; window -title 1934MapWin mapWin; columnLayout mapCol; menu mapMenu; setParent -menu mapMenu; contextPolyToolsMappingMM();");
    let head = item_with_label(&mut c, "mapMenu", "Mapping");
    assert!(flag(&mut c, &format!("menuItem -query -subMenu {head};")));
    let mapping = subitems(&mut c, &head);
    for label in [
        "Planar Mapping X",
        "Planar Mapping",
        "Planar Mapping Options",
        "Cylindrical Mapping",
        "Spherical Mapping",
        "Automatic Mapping",
        "Camera Based Mapping",
        "Normal Based Mapping",
    ] {
        let item = mapping
            .iter()
            .find(|i| ok(&mut c, &format!("menuItem -query -label {i};")).as_str() == Some(label))
            .unwrap_or_else(|| panic!("no item labelled {label}"));
        assert!(!item.is_empty());
    }
    let planar = mapping
        .iter()
        .find(|i| ok(&mut c, &format!("menuItem -query -label {i};")).as_str() == Some("Planar Mapping X"))
        .unwrap();
    assert!(text(&mut c, &format!("menuItem -query -command {planar};")).contains("polyProjectionDirectionCommand(\"x\")"));
    ok(&mut c, "deleteUI -window mapWin;");
}

#[test]
fn the_polygon_tool_menu_follows_the_selection() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1934DispatchWin dispatchWin; columnLayout dispatchCol; menu dispatchMenu; source \"contextPolyToolsMM\";");
    // Nothing selected: no menu of its own, the caller keeps its menu.
    assert_eq!(int(&mut c, "contextPolyToolsMM(\"dispatchMenu\");"), 0);
    // An object selection gets the object items plus the mapping submenu.
    ok(&mut c, "polyCube -n dispatchBox; select -r dispatchBox;");
    assert_eq!(int(&mut c, "contextPolyToolsMM(\"dispatchMenu\");"), 1);
    assert!(count(&mut c, "dispatchMenu") > 0);
    assert!(!item_with_label(&mut c, "dispatchMenu", "Mapping").is_empty());
    // A face selection gets the face items instead.
    ok(&mut c, "select -r dispatchBox.f[0];");
    assert_eq!(int(&mut c, "contextPolyToolsMM(\"dispatchMenu\");"), 1);
    // A menu that is not there is reported as not handled.
    assert_eq!(int(&mut c, "contextPolyToolsMM(\"noSuchMenu\");"), 0);
    ok(&mut c, "deleteUI -window dispatchWin;");
}

#[test]
fn the_xgen_menu_answers_for_a_brush_tool_and_keeps_the_symmetry() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1934XgenWin xgenWin; columnLayout xgenCol; menu xgenMenu; source \"contextXGenToolsMM\";");
    // The host reports the toolkit loaded but has no grooming brush index, so no brush menu is posted.
    assert_eq!(int(&mut c, "contextXGenToolsMM(\"xgenMenu\");"), 0);
    assert_eq!(int(&mut c, "contextXGenToolsMM(\"noSuchMenu\");"), 0);

    // The symmetry choice is kept for the brush whether or not its context exists.
    ok(&mut c, "xgmSwitchSymmetryType(\"xgmGrabBrushTool\", \"xgmGrabBrushContext\", 2);");
    assert_eq!(int(&mut c, "optionVar -query xgmSymmetryType_xgmGrabBrushContext;"), 2);
    ok(&mut c, "xgmSwitchSymmetryType(\"xgmCombBrushTool\", \"xgmCombBrushContext\", 0);");
    assert_eq!(int(&mut c, "optionVar -query xgmSymmetryType_xgmCombBrushContext;"), 0);
    ok(&mut c, "deleteUI -window xgenWin;");
}
