//! Issue 1939: the bridge-or-fill switch, the pose interpolator delete, the topological symmetry seam pick, pivot key
//! updates, the bevel, smart extrude and split tool menus and their helpers, the UV loop helpers, the portable string
//! helpers, the pose editor controller window, cloth removal, the render layer preset menu, and the redirection, bridge,
//! chip off and mirror page callbacks.
//!
//! Each helper is called through its documented arguments and the result is read back from the scene, the controls or the
//! option variables. Where the host has no pose interpolator manager, seam context, Type channels or nCloth solver pieces,
//! the procedure keeps its state and reports itself, and the limit is in `docs/SCRIPT_GAPS.md`.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn flag(c: &mut Core, src: &str) -> bool {
    ok(c, src).as_bool().unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn float(c: &mut Core, src: &str) -> f64 {
    ok(c, src).as_f64().unwrap_or_else(|| panic!("{src} is not a number"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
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
        .filter(|l| l.contains("procs_issue_1939.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

const FILES: &[(&str, &[&str])] = &[
    ("performBridgeOrFill", &["isOneHoleSelected", "performBridgeOrFill"]),
    ("performCreateCharacter", &["redirectionDisabledCB", "redirectionEnabledCB"]),
    ("performInterpolatorDelete", &["deletePoseInterpolatorGroup", "performInterpolatorDelete"]),
    ("performPolyBridgeEdge", &["updateDirections", "updatePolyBridgeEdgeUI"]),
    ("performPolyChipOff", &["disableCurveExtrusion", "enableCurveExtrusion"]),
    ("performPolyMirror", &["updateGeoType", "updateMirrorAxis"]),
    ("pickTopoSymmetryEdge", &["activateTopoSymmetry", "pickTopoSymmetryEdge"]),
    ("pivotKeyUpdate", &["pivotKeyUpdate", "pivotKeyUpdateOneFrame"]),
    ("polyBevelOptionsPopup", &["polyBevelInvertCallback", "polyBevelOptionsPopup"]),
    ("polyRotateUVsByVertex", &["getLoopVertices", "getUVsForVertsInFace"]),
    ("polySmartExtrudeOptionsPopup", &["polySmartExtrudeOptionsPopup", "setOrientationTo"]),
    ("polySplit2Values", &["polySplit2Values", "polySplit2ValuesSetColor"]),
    ("portableString", &["portableString", "quoteUfeStringIfNotQuoted"]),
    ("poseEditorNewControllerWindow", &["poseEditorAddController", "poseEditorNewControllerWindow"]),
    ("removeNCloth", &["removeNCloth", "transferWrapConns"]),
    ("renderLayerPresetMenu", &["renderLayerPresetMenu", "saveNodePresetCB"]),
];

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    // The helpers of polyRotateUVsByVertex.mel are covered here; its command row is the host's own command and keeps the
    // native-command evidence.
    assert_eq!(rows.len(), 32, "the batch procedure rows this test covers");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{}: status", row[0]);
        ok(&mut c, &format!("source \"{}\";", row[3].trim_end_matches(".mel")));
        assert_eq!(int(&mut c, &format!("exists {};", row[0])), 1, "{}", row[0]);
    }
    let command_row: Vec<Vec<String>> = include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.starts_with("polyRotateUVsByVertex\t"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect();
    assert_eq!(command_row.len(), 1);
    assert_eq!(command_row[0][4], "done");
    assert_eq!(command_row[0][5], "native command");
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
fn a_closed_border_is_recognised_and_filled() {
    let mut c = Core::new();
    ok(&mut c, "source \"performBridgeOrFill\"; polyCube -n holeBox;");
    ok(&mut c, "select -r holeBox.f[0]; polyDelFacet;");
    // The border edges are the ones with a single face.
    ok(
        &mut c,
        "select -r holeBox; string $all[] = `polyListComponentConversion -toEdge`;
         string $edges[] = `filterExpand -expand true -selectionMask 32 $all`;
         string $border[]; string $info[] = `polyInfo -edgeToFace $edges`;
         int $i = 0; for ($line in $info) { string $parts[]; tokenize $line $parts;
             if (size($parts) == 3) $border[size($border)] = $edges[$i]; $i++; }
         optionVar -intValue holeBorderCount `size($border)`; select -r $border;",
    );
    assert_eq!(int(&mut c, "optionVar -query holeBorderCount;"), 4);
    assert_eq!(int(&mut c, "isOneHoleSelected();"), 1);

    // A selection with an inner edge in it is not a hole.
    ok(&mut c, "select -r holeBox; string $all[] = `polyListComponentConversion -toEdge`;
         string $edges[] = `filterExpand -expand true -selectionMask 32 $all`; select -r $edges;");
    assert_eq!(int(&mut c, "isOneHoleSelected();"), 0);
    // Nor is a vertex selection.
    ok(&mut c, "select -r holeBox.f[0];");
    assert_eq!(int(&mut c, "isOneHoleSelected();"), 0);

    // Filling the hole puts the face back.
    let before = int(&mut c, "polyEvaluate -face holeBox;");
    ok(&mut c, "select -r holeBox; string $all[] = `polyListComponentConversion -toEdge`;
         string $edges[] = `filterExpand -expand true -selectionMask 32 $all`;
         string $border[]; string $info[] = `polyInfo -edgeToFace $edges`;
         int $i = 0; for ($line in $info) { string $parts[]; tokenize $line $parts;
             if (size($parts) == 3) $border[size($border)] = $edges[$i]; $i++; }
         select -r $border; performBridgeOrFill();");
    assert!(int(&mut c, "polyEvaluate -face holeBox;") > before);
    // With the hole closed the border edges are gone, so the selection is no longer one hole.
    assert_eq!(int(&mut c, "isOneHoleSelected();"), 0);
}

#[test]
fn deleted_pose_interpolators_come_from_the_editor_tree() {
    let mut c = Core::new();
    ok(&mut c, "source \"performInterpolatorDelete\";");
    // Nothing picked is an error.
    let err = c.mel_checked("performInterpolatorDelete();").unwrap_err();
    assert!(err.contains("Select a pose interpolator"), "{err}");

    // An interpolator picked in the tree is deleted; the host has no delete procedure, so the answer is still a yes.
    ok(
        &mut c,
        "window -title 1939PoseWin poseWin; columnLayout poseCol; treeView -numberOfButtons 1 poseEditorTreeView;
         treeView -edit -addItem \"interp1\" \"\" poseEditorTreeView;
         treeView -edit -selectItem \"interp1\" true poseEditorTreeView;",
    );
    assert_eq!(int(&mut c, "performInterpolatorDelete();"), 1);

    // A group is deleted through the manager, which this host does not have; the group is reported and left alone.
    ok(&mut c, "treeView -edit -addItem \"-3\" \"\" poseEditorTreeView; treeView -edit -selectItem \"-3\" true poseEditorTreeView;");
    assert_eq!(int(&mut c, "performInterpolatorDelete();"), 1);
    ok(&mut c, "deletePoseInterpolatorGroup(\"3\");");
    ok(&mut c, "deleteUI -window poseWin;");
}

#[test]
fn the_symmetry_seam_pick_restores_the_old_state() {
    let mut c = Core::new();
    ok(&mut c, "source \"pickTopoSymmetryEdge\"; polyCube -n symBox;");
    ok(&mut c, "select -r symBox.e[0];");
    // The restore puts the component mask back, clears the pick, and keeps the seam.
    ok(&mut c, "activateTopoSymmetry(\"symBox.e[0]\", {}, {}, \"edge\", \"\", 1);");
    assert_eq!(text(&mut c, "optionVar -query pickTopoSymmetrySeam;"), "symBox.e[0]");
    assert_eq!(strings(&mut c, "ls -selection;"), Vec::<String>::new());
    assert!(flag(&mut c, "selectType -query -edge;"));

    // A saved selection and highlight come back, and the command runs once.
    ok(&mut c, "select -r symBox.f[0];");
    ok(&mut c, "activateTopoSymmetry(\"symBox.e[0]\", {\"symBox.f[0]\"}, {}, \"facet\", \"optionVar -intValue toposymPost 1\", 0);");
    assert_eq!(strings(&mut c, "ls -selection;"), vec!["symBox.f[0]".to_string()]);
    assert_eq!(int(&mut c, "optionVar -query toposymPost;"), 1);
    assert!(flag(&mut c, "selectType -query -facet;"));

    // The pick tool enters a context of its own and keeps the selection it found.
    ok(&mut c, "select -r symBox.e[0]; pickTopoSymmetryEdge(\"\", 1);");
    let context = text(&mut c, "currentCtx;");
    assert_ne!(context, "selectSuperContext");
    assert!(flag(&mut c, &format!("contextInfo -exists {context};")));
}

#[test]
fn pivot_keys_are_updated_for_every_pivot_key() {
    let mut c = Core::new();
    ok(&mut c, "source \"pivotKeyUpdate\"; source \"pivotKeyCur\"; polyCube -n pivotBox; select -r pivotBox;");
    ok(&mut c, "currentTime 1; pivotKeyCur(); currentTime 10; pivotKey(0.5, 0.5, 0.5); currentTime 4;");
    ok(&mut c, "pivotKeyUpdate();");
    assert_eq!(int(&mut c, "optionVar -query pivotKeyUpdateCount;"), 2, "a key on each pivot frame");
    assert!((float(&mut c, "currentTime -query;") - 4.0).abs() < 1e-6, "the time comes back");
    ok(&mut c, "pivotKeyUpdateOneFrame();");
    assert!((float(&mut c, "currentTime -query;") - 4.0).abs() < 1e-6);

    // No pivot key yet means nothing to remake.
    ok(&mut c, "polyCube -n plainPivot; select -r plainPivot;");
    ok(&mut c, "pivotKeyUpdate();");
    assert_eq!(int(&mut c, "optionVar -query pivotKeyUpdateCount;"), 0);
    // Without a selection the procedure says so.
    ok(&mut c, "select -clear;");
    let err = c.mel_checked("pivotKeyUpdate();").unwrap_err();
    assert!(err.contains("Select the object"), "{err}");
}

#[test]
fn the_bevel_menu_softens_hardens_and_inverts() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1939BevelWin bevelWin; columnLayout bevelCol; menu bevelMenu; setParent -menu bevelMenu;");
    ok(&mut c, "source \"polyBevelOptionsPopup\"; polyCube -n bevelBox; select -r bevelBox.f[0]; polyBevel -ch 1 -offset 0.2;");
    ok(&mut c, "polyBevelOptionsPopup(\"polyBevelFace1\");");
    let items = strings(&mut c, "menu -query -itemArray bevelMenu;");
    assert_eq!(items.len(), 4, "{items:?}");
    let labels: Vec<String> = items
        .iter()
        .map(|i| text(&mut c, &format!("menuItem -query -label {i};")))
        .collect();
    for label in ["Automatic Fit", "Soften or Harden Edges", "Segments", "Invert Bevel"] {
        assert!(labels.contains(&label.to_string()), "{label} in {labels:?}");
    }

    // Inverting turns automatic fit off and flips the roundness.
    ok(&mut c, "setAttr polyBevelFace1.autoFit 1; setAttr polyBevelFace1.roundness 0.5;");
    ok(&mut c, "polyBevelInvertCallback(\"polyBevelFace1\");");
    assert!(!flag(&mut c, "getAttr polyBevelFace1.autoFit;"));
    assert!((float(&mut c, "getAttr polyBevelFace1.roundness;") + 0.5).abs() < 1e-6);
    assert!((float(&mut c, "optionVar -query polyBevelInvertRoundness;") + 0.5).abs() < 1e-6);
    // The clamp stops at -1.
    ok(&mut c, "setAttr polyBevelFace1.roundness 2.0; polyBevelInvertCallback(\"polyBevelFace1\");");
    assert!((float(&mut c, "getAttr polyBevelFace1.roundness;") + 1.0).abs() < 1e-6);
    ok(&mut c, "polyBevelInvertCallback(\"noSuchNode\");");
    ok(&mut c, "deleteUI -window bevelWin;");
}

#[test]
fn the_uv_loop_helpers_walk_the_face_and_find_its_uvs() {
    let mut c = Core::new();
    ok(&mut c, "source \"polyRotateUVsByVertex\"; polyPlane -n uvPlane -width 1 -height 1 -subdivisionsX 2 -subdivisionsY 2;");
    ok(&mut c, "select -r uvPlane.f[0];");
    let verts = strings(&mut c, "getLoopVertices();");
    assert_eq!(verts.len(), 4, "{verts:?}");
    assert!(verts[0].starts_with("uvPlane.vtx["), "{verts:?}");
    // Every vertex appears once.
    let mut unique = verts.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 4);
    let uvs = strings(&mut c, "getUVsForVertsInFace(getLoopVertices(), \"uvPlane.f[0]\");");
    assert_eq!(uvs.len(), 4, "{uvs:?}");
    assert!(uvs.iter().all(|u| u.starts_with("uvPlane.map[")), "{uvs:?}");

    // With no single face selected there is no loop.
    ok(&mut c, "select -clear;");
    assert_eq!(strings(&mut c, "getLoopVertices();"), Vec::<String>::new());
}

#[test]
fn the_smart_extrude_menu_sets_the_orientation() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1939ExtrudeWin extrudeWin; columnLayout extrudeCol; menu extrudeMenu; setParent -menu extrudeMenu;");
    ok(&mut c, "source \"polySmartExtrudeOptionsPopup\"; polyCube -n extrudeBox; select -r extrudeBox.f[0]; polySmartExtrude -ch 1;");
    ok(&mut c, "polySmartExtrudeOptionsPopup(\"polySmartExtrude1\");");
    let items = strings(&mut c, "menu -query -itemArray extrudeMenu;");
    assert_eq!(items.len(), 3, "{items:?}");
    let labels: Vec<String> = items
        .iter()
        .map(|i| text(&mut c, &format!("menuItem -query -label {i};")))
        .collect();
    assert_eq!(labels, vec!["World".to_string(), "Component".to_string(), "Object".to_string()]);

    ok(&mut c, "setOrientationTo(\"polySmartExtrude1\", 0);");
    assert_eq!(int(&mut c, "optionVar -query polySmartExtrudeOrientation;"), 0);
    assert_eq!(text(&mut c, "optionVar -query polySmartExtrudePivotOrientation;"), "0 0 0");
    // The component and object orientations come from the channels the node has, or from the option variables.
    ok(&mut c, "optionVar -floatValue polySmartExtrudeCompOrientationX 10; optionVar -floatValue polySmartExtrudeCompOrientationY 20; optionVar -floatValue polySmartExtrudeCompOrientationZ 30;");
    ok(&mut c, "setOrientationTo(\"polySmartExtrude1\", 1);");
    assert_eq!(int(&mut c, "optionVar -query polySmartExtrudeOrientation;"), 1);
    assert_eq!(text(&mut c, "optionVar -query polySmartExtrudePivotOrientation;"), "10 20 30");
    ok(&mut c, "setOrientationTo(\"polySmartExtrude1\", 2);");
    assert_eq!(int(&mut c, "optionVar -query polySmartExtrudeOrientation;"), 2);
    ok(&mut c, "deleteUI -window extrudeWin;");
}

#[test]
fn the_split_page_reads_and_writes_its_colours() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1939SplitWin splitWin; columnLayout splitCol;");
    for control in [
        "PolySplit2DetachEdges",
        "PolySplit2ConstrainToEdge",
        "PolySplit2InsertWithEdgeFlow",
        "PolySplit2AdjustEdgeFlow",
        "PolySplit2EdgeMagnets",
        "PolySplit2SnapTolerance",
    ] {
        match control {
            "PolySplit2AdjustEdgeFlow" | "PolySplit2SnapTolerance" => {
                ok(&mut c, &format!("floatSliderGrp {control};"));
            }
            "PolySplit2EdgeMagnets" => {
                ok(&mut c, &format!("intFieldGrp {control};"));
            }
            _ => {
                ok(&mut c, &format!("checkBoxGrp {control};"));
            }
        }
    }
    for control in [
        "polySplit2EdgeColorSlider",
        "polySplit2FaceColorSlider",
        "polySplit2VertexColorSlider",
        "polySplit2MagnetColorSlider",
        "polySplit2PSHColorSlider",
        "polySplit2LineColorSlider",
    ] {
        ok(&mut c, &format!("colorSliderGrp {control};"));
    }
    ok(&mut c, "source \"polySplit2Values\"; polySplitCtx2 splitCtx;");
    ok(&mut c, "optionVar -intValue polySplit2_detachEdges 1; optionVar -intValue polySplit2_insertWithEdgeFlow 1;");
    ok(&mut c, "optionVar -intValue polySplit2_edgeMagnets 3; optionVar -floatValue polySplit2_snappingTolerance 0.25;");
    ok(&mut c, "optionVar -stringValue polySplit2_splitLineColor \"0 0.5 1\";");
    ok(&mut c, "polySplit2Values(\"splitCtx\");");
    assert!(flag(&mut c, "checkBoxGrp -query -value1 PolySplit2DetachEdges;"));
    assert!(flag(&mut c, "checkBoxGrp -query -value1 PolySplit2InsertWithEdgeFlow;"));
    assert!(flag(&mut c, "floatSliderGrp -query -enable PolySplit2AdjustEdgeFlow;"));
    assert_eq!(int(&mut c, "intFieldGrp -query -value1 PolySplit2EdgeMagnets;"), 3);
    assert!((float(&mut c, "floatSliderGrp -query -value PolySplit2SnapTolerance;") - 0.25).abs() < 1e-6);
    // A colour control's colour goes back to the option variable and the context.
    ok(&mut c, "colorSliderGrp -edit -rgbValue 0.2 0.4 0.6 polySplit2EdgeColorSlider;");
    ok(&mut c, "polySplit2ValuesSetColor(\"splitCtx\", \"snappedToEdgeColor\", \"polySplit2EdgeColorSlider\");");
    assert_eq!(
        text(&mut c, "optionVar -query polySplit2_snappedToEdgeColor;"),
        "0.2 0.4 0.6"
    );
    // A control that is not there is left alone.
    ok(&mut c, "polySplit2ValuesSetColor(\"splitCtx\", \"x\", \"noSuchControl\");");
    ok(&mut c, "deleteUI -window splitWin;");
}

#[test]
fn portable_strings_are_quoted_and_escaped() {
    let mut c = Core::new();
    ok(&mut c, "source \"portableString\";");
    assert_eq!(text(&mut c, "portableString(\"print(\\\"foo\\\")\");"), "\"print(\\\"foo\\\")\"");
    assert_eq!(text(&mut c, "portableString(\"a\\\\b\");"), "\"a\\\\b\"");
    assert_eq!(text(&mut c, "portableString(\"plain\");"), "\"plain\"");
    // A scene object's name is not quoted.
    ok(&mut c, "polyCube -n portableBox;");
    assert_eq!(text(&mut c, "quoteUfeStringIfNotQuoted(\"portableBox\");"), "portableBox");
    // A path is, once.
    assert_eq!(text(&mut c, "quoteUfeStringIfNotQuoted(\"a|b|c\");"), "\"a|b|c\"");
    assert_eq!(text(&mut c, "quoteUfeStringIfNotQuoted(\"\\\"a|b|c\\\"\");"), "\"a|b|c\"");
}

#[test]
fn the_pose_controller_window_connects_a_driver() {
    let mut c = Core::new();
    ok(&mut c, "source \"poseEditorNewControllerWindow\"; polyCube -n driverBox; addAttr -longName drivers -multi -attributeType message driverBox;");
    ok(&mut c, "poseEditorNewControllerWindow(\"driverBox.drivers\");");
    assert!(flag(&mut c, "window -exists $newControllerWindow;"));
    assert!(flag(&mut c, "textField -exists attrTextField;"));
    ok(&mut c, "textField -edit -text \"driverBox.tx\" attrTextField;");
    ok(&mut c, "poseEditorAddController(\"\", \"driverBox.drivers\");");
    assert_eq!(text(&mut c, "connectionInfo -sourceFromDestination driverBox.drivers[1];"), "driverBox.translateX");
    assert_eq!(int(&mut c, "optionVar -query poseEditorLastControllerIndex;"), 1);
    // No attribute named in the field does nothing.
    ok(&mut c, "textField -edit -text \"\" attrTextField; poseEditorAddController(\"\", \"driverBox.drivers\");");
    ok(&mut c, "if (`window -exists $newControllerWindow`) deleteUI -window $newControllerWindow;");
}

#[test]
fn cloth_nodes_are_removed_and_wrap_connections_can_move() {
    let mut c = Core::new();
    ok(&mut c, "source \"removeNCloth\"; polyCube -n clothBox; select -r clothBox;");
    // A mesh with no cloth is reported and left alone.
    ok(&mut c, "removeNCloth(\"selected\");");
    assert_eq!(int(&mut c, "size(`ls -type nCloth`);"), 0);
    // Every cloth is removed.
    ok(&mut c, "createNode -name clothNode nCloth;");
    assert_eq!(int(&mut c, "size(`ls -type nCloth`);"), 1);
    ok(&mut c, "removeNCloth(\"allNCloths\");");
    assert_eq!(int(&mut c, "size(`ls -type nCloth`);"), 0);
    ok(&mut c, "removeNCloth(\"allNRigids\");");
    // Wrap connections: a plug that is not a driver point is left as it is.
    ok(&mut c, "polyCube -n wrapBox; string $plugs[] = { \"wrapBox.tx\" }; transferWrapConns($plugs, \"wrapBox\");");
    ok(&mut c, "string $none[] = {}; transferWrapConns($none, \"wrapBox\");");
    assert_eq!(float(&mut c, "getAttr wrapBox.tx;"), 0.0);
}

#[test]
fn the_render_layer_preset_menu_lists_and_saves_presets() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1939PresetWin presetWin; columnLayout presetCol; menu presetMenu; setParent -menu presetMenu;");
    ok(&mut c, "source \"renderLayerPresetMenu\";");
    ok(&mut c, "renderLayerPresetMenu(\"presetMenu\", \"defaultRenderGlobals\");");
    let items = strings(&mut c, "menu -query -itemArray presetMenu;");
    assert!(items.len() >= 9, "{items:?}");
    let labels: Vec<String> = items
        .iter()
        .map(|i| text(&mut c, &format!("menuItem -query -label {i};")))
        .collect();
    for label in ["Luminance Depth", "Geometry Matte", "Diffuse", "Specular", "Shadow", "Save Preset", "Delete Preset"] {
        assert!(labels.contains(&label.to_string()), "{label} in {labels:?}");
    }
    // The presets the node already has are listed to apply.
    let presets = strings(&mut c, "nodePreset -list defaultRenderGlobals;");
    assert!(!presets.is_empty());
    for preset in &presets {
        assert!(labels.contains(preset), "{preset} in {labels:?}");
    }
    // Saving asks through the host's preset dialog; it must not fail.
    ok(&mut c, "saveNodePresetCB(\"defaultRenderGlobals\");");
    ok(&mut c, "deleteUI -window presetWin;");
}

#[test]
fn the_character_redirection_rows_follow_the_box() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1939CharWin charWin; columnLayout charCol; source \"performCreateCharacter\";");
    ok(&mut c, "checkBoxGrp createCharacterRedirectBox;");
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 1 -label1 \"a\" createCharacterRotationTranslationRB;");
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 1 -label1 \"b\" createCharacterRotationRB;");
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 1 -label1 \"c\" createCharacterTranslationRB;");

    ok(&mut c, "redirectionEnabledCB();");
    assert!(flag(&mut c, "radioButtonGrp -query -enable createCharacterRotationRB;"));
    assert!(flag(&mut c, "radioButtonGrp -query -enable createCharacterTranslationRB;"));
    assert_eq!(int(&mut c, "optionVar -query createCharacterRedirectionEnabled;"), 1);
    ok(&mut c, "redirectionDisabledCB();");
    assert!(!flag(&mut c, "radioButtonGrp -query -enable createCharacterRotationRB;"));
    assert_eq!(int(&mut c, "optionVar -query createCharacterRedirectionEnabled;"), 0);

    ok(&mut c, "radioButtonGrp -edit -select 1 createCharacterTranslationRB; createCharacterRedirectionCB();");
    assert_eq!(int(&mut c, "optionVar -query createCharacterRedirection;"), 2);
    ok(&mut c, "radioButtonGrp -edit -select 1 createCharacterRotationRB; createCharacterRedirectionCB();");
    assert_eq!(int(&mut c, "optionVar -query createCharacterRedirection;"), 1);
    ok(&mut c, "deleteUI -window charWin;");
}

#[test]
fn the_bridge_direction_and_curve_rows_follow_their_choices() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1939BridgeWin bridgeWin; columnLayout bridgeCol; source \"performPolyBridgeEdge\";");
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 3 polyBridgeEdgeTypeRadio;");
    ok(&mut c, "floatSliderGrp polyBridgeEdgeTwistSlider; floatSliderGrp polyBridgeEdgeTaperSlider;");
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 2 PolyBridgeEdgeDirectionOptionRadio;");
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 2 PolyBridgeEdgeSourceDirOptionRadio;");
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 2 PolyBridgeEdgeTargetDirOptionRadio;");

    // A straight bridge cannot twist or taper; a curved one can.
    ok(&mut c, "radioButtonGrp -edit -select 1 polyBridgeEdgeTypeRadio; updatePolyBridgeEdgeUI();");
    assert!(!flag(&mut c, "floatSliderGrp -query -enable polyBridgeEdgeTwistSlider;"));
    assert!(!flag(&mut c, "floatSliderGrp -query -enable polyBridgeEdgeTaperSlider;"));
    ok(&mut c, "radioButtonGrp -edit -select 2 polyBridgeEdgeTypeRadio; updatePolyBridgeEdgeUI();");
    assert!(flag(&mut c, "floatSliderGrp -query -enable polyBridgeEdgeTwistSlider;"));
    assert!(flag(&mut c, "floatSliderGrp -query -enable polyBridgeEdgeTaperSlider;"));
    ok(&mut c, "radioButtonGrp -edit -select 3 polyBridgeEdgeTypeRadio; updatePolyBridgeEdgeUI();");
    assert!(flag(&mut c, "floatSliderGrp -query -enable polyBridgeEdgeTaperSlider;"));

    // The direction rows are live only for a custom direction.
    ok(&mut c, "radioButtonGrp -edit -select 1 PolyBridgeEdgeDirectionOptionRadio; updateDirections();");
    assert!(!flag(&mut c, "radioButtonGrp -query -enable PolyBridgeEdgeSourceDirOptionRadio;"));
    ok(&mut c, "radioButtonGrp -edit -select 2 PolyBridgeEdgeDirectionOptionRadio; updateDirections();");
    assert!(flag(&mut c, "radioButtonGrp -query -enable PolyBridgeEdgeSourceDirOptionRadio;"));
    assert!(flag(&mut c, "radioButtonGrp -query -enable PolyBridgeEdgeTargetDirOptionRadio;"));
    assert_eq!(int(&mut c, "optionVar -query polyBridgeEdgeDirectionOption;"), 1);
    ok(&mut c, "deleteUI -window bridgeWin;");
}

#[test]
fn the_chip_off_curve_rows_are_turned_on_and_off() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1939ChipWin chipWin; columnLayout chipCol; source \"performPolyChipOff\";");
    ok(&mut c, "floatSliderGrp polyChipOffTaper; floatSliderGrp polyChipOffTwist; floatSliderGrp polyChipOffRandom;");
    ok(&mut c, "enableCurveExtrusion();");
    assert!(flag(&mut c, "floatSliderGrp -query -enable polyChipOffTaper;"));
    assert!(flag(&mut c, "floatSliderGrp -query -enable polyChipOffTwist;"));
    assert!(!flag(&mut c, "floatSliderGrp -query -enable polyChipOffRandom;"));
    assert_eq!(int(&mut c, "optionVar -query polyChipOffUseCurve;"), 1);
    ok(&mut c, "disableCurveExtrusion();");
    assert!(!flag(&mut c, "floatSliderGrp -query -enable polyChipOffTaper;"));
    assert!(flag(&mut c, "floatSliderGrp -query -enable polyChipOffRandom;"));
    assert_eq!(int(&mut c, "optionVar -query polyChipOffUseCurve;"), 0);
    // With none of the rows on the page the procs still record the state.
    ok(&mut c, "deleteUI -window chipWin; window -title 1939ChipWin2 chipWin2; columnLayout chipCol2; enableCurveExtrusion(); disableCurveExtrusion();");
    assert_eq!(int(&mut c, "optionVar -query polyChipOffUseCurve;"), 0);
    ok(&mut c, "deleteUI -window chipWin2;");
}

#[test]
fn the_mirror_rows_follow_the_geometry_and_axis() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1939MirrorWin mirrorWin; columnLayout mirrorCol; source \"performPolyMirror\";");
    ok(&mut c, "checkBoxGrp polyMirrorCutBox; radioButtonGrp -numberOfRadioButtons 3 polyMirrorPositionRadio;");
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 2 polyMirrorDirectionRadio; checkBoxGrp polyMirrorFlipUVsBox;");
    ok(&mut c, "optionMenuGrp polyMirrorMergeMenu; menuItem; menuItem; menuItem; floatSliderGrp polyMirrorThresholdSlider;");

    // A geometry mirror can cut and flip UVs; an instance cannot.
    ok(&mut c, "optionVar -intValue polyMirrorGeoType 1; updateGeoType();");
    assert!(flag(&mut c, "checkBoxGrp -query -enable polyMirrorCutBox;"));
    assert!(flag(&mut c, "checkBoxGrp -query -enable polyMirrorFlipUVsBox;"));
    ok(&mut c, "optionVar -intValue polyMirrorGeoType 2; updateGeoType();");
    assert!(!flag(&mut c, "checkBoxGrp -query -enable polyMirrorFlipUVsBox;"));

    // The direction row is live for the object's plane, or when the far side is cut.
    ok(&mut c, "radioButtonGrp -edit -select 2 polyMirrorPositionRadio; checkBoxGrp -edit -value1 0 polyMirrorCutBox; updateMirrorAxis();");
    assert!(flag(&mut c, "radioButtonGrp -query -enable polyMirrorDirectionRadio;"));
    assert_eq!(int(&mut c, "optionVar -query polyMirrorDirectionEnabled;"), 1);
    ok(&mut c, "radioButtonGrp -edit -select 1 polyMirrorPositionRadio; checkBoxGrp -edit -value1 0 polyMirrorCutBox; updateMirrorAxis();");
    assert!(!flag(&mut c, "radioButtonGrp -query -enable polyMirrorDirectionRadio;"));
    ok(&mut c, "checkBoxGrp -edit -value1 1 polyMirrorCutBox; updateMirrorAxis();");
    assert!(flag(&mut c, "radioButtonGrp -query -enable polyMirrorDirectionRadio;"));
    ok(&mut c, "deleteUI -window mirrorWin;");
}
