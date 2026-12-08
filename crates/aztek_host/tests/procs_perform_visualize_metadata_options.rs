//! The metadata visualization option box: the stream and member lists, the stored stream and member, the saved per-stream
//! settings, the colour range and method switches and the command the settings build.

use aztek_host::Core;
use serde_json::Value;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn list(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src).as_array().map(|a| a.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default()
}

fn core() -> Core {
    let mut c = Core::new();
    ok(&mut c, "source performVisualizeMetadataOptions;");
    ok(&mut c, "optionVar -stringValue metadataVisualFallbackStreams \"weights,colors\";");
    ok(&mut c, "optionVar -stringValue metadataVisualFallbackMembers \"weight:float,colour:string\";");
    ok(&mut c, "polyCube -name PVMShape;");
    c
}

fn run_batch_script() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/perform_visualize_metadata_options.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"performVisualizeMetadataOptions.mel") {
            assert_eq!(int(&mut c, &format!("exists {};", fields[0])), 1, "{}", fields[0]);
        }
    }
}

#[test]
fn names_join_the_three_parts() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    assert_eq!(text(&mut c, "buildMemberName(\"weight\", \"float\");"), "weight.float");
    assert_eq!(text(&mut c, "buildStreamMemberName(\"weights\", \"weight.float\");"), "weights.weight.float");
}

#[test]
fn the_current_member_comes_from_the_stream_list() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "optionVar -stringValue metadataVisualCurrentStreamMember \"\";");
    assert_eq!(text(&mut c, "getCurrentStreamMember();"), "weights.weight.float");
    // A chosen member is kept.
    ok(&mut c, "activateStreamMember(\"colors.colour.string\");");
    assert_eq!(text(&mut c, "optionVar -query metadataVisualCurrentStreamMember;"), "colors.colour.string");
    assert_eq!(text(&mut c, "getCurrentStreamMember();"), "colors.colour.string");
}

#[test]
fn the_command_follows_the_method_and_range() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "optionVar -stringValue metadataVisualCurrentStreamMember \"weights.weight.float\";");
    // The box keeps a per-stream setting, so the range comes from the saved entry.
    for src in [
        "global string $gMetadataSavedStreamMembers[]; $gMetadataSavedStreamMembers = {\"weights.weight.float\"};",
        "global int $gMetadataSavedVisualMethodSettings[]; $gMetadataSavedVisualMethodSettings = {1};",
        "global int $gMetadataSavedDataRemappingSettings[]; $gMetadataSavedDataRemappingSettings = {4};",
        "global float $gMetadataSavedRangeSettings[]; $gMetadataSavedRangeSettings = {0.2, 0.8};",
        "global int $gMetadataSavedInterpolationSettings[]; $gMetadataSavedInterpolationSettings = {0};",
        "global float $gMetadataSavedRayScaleSettings[]; $gMetadataSavedRayScaleSettings = {1.0};",
    ] {
        ok(&mut c, src);
    }
    let command = text(&mut c, "performVisualizeMetadataOptions(2);");
    assert!(command.starts_with("showMetadata -stream \"weights\" -member \"weight\""), "{command}");
    assert!(command.contains("-method \"color\""), "{command}");
    assert!(command.contains("-range 0.2 0.8"), "{command}");
    assert!(command.ends_with("\"PVMShapeShape\""), "{command}");
    // The ray method passes the ray scale instead; a string member is always drawn as text.
    ok(&mut c, "$gMetadataSavedVisualMethodSettings[0] = 3;");
    ok(&mut c, "$gMetadataSavedRayScaleSettings[0] = 2.5;");
    let ray = text(&mut c, "performVisualizeMetadataOptions(2);");
    assert!(ray.contains("-method \"ray\"") && ray.contains("-rayScale 2.5"), "{ray}");
    ok(&mut c, "optionVar -stringValue metadataVisualCurrentStreamMember \"colors.colour.string\";");
    let string = text(&mut c, "performVisualizeMetadataOptions(2);");
    assert!(string.contains("-method \"string\""), "{string}");
}

#[test]
fn the_box_lists_streams_and_members_and_switches() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "optionVar -stringValue metadataVisualCurrentStreamMember \"weights.weight.float\";");
    ok(&mut c, "performVisualizeMetadataOptions(1);");
    assert_eq!(list(&mut c, "optionMenuGrp -q -itemListLong streamToVisualizeWidget;").len(), 2);
    assert_eq!(int(&mut c, "optionMenuGrp -q -select streamToVisualizeWidget;"), 1);
    assert_eq!(list(&mut c, "optionMenuGrp -q -itemListLong memberListWidget;").len(), 2);
    // Choosing a stream rebuilds its members and refreshes the method.
    ok(&mut c, "optionMenuGrp -e -select 2 streamToVisualizeWidget; switchStream(1);");
    assert_eq!(int(&mut c, "optionMenuGrp -q -select memberListWidget;"), 1);
    // A string member dims the method buttons and selects String.
    ok(&mut c, "optionMenuGrp -e -select 2 memberListWidget; switchMember();");
    assert_eq!(int(&mut c, "radioButtonGrp -q -select VisualMethodWidget;"), 2);
    assert_eq!(ok(&mut c, "radioButtonGrp -q -enable1 VisualMethodWidget;"), Value::Bool(false));
}

#[test]
fn the_colour_range_and_method_switches_show_their_parts() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "optionVar -stringValue metadataVisualCurrentStreamMember \"weights.weight.float\";");
    ok(&mut c, "performVisualizeMetadataOptions(1);");
    ok(&mut c, "radioButtonGrp -e -select 4 ColorRemapWidget; switchColorRemmapType();");
    assert_eq!(ok(&mut c, "frameLayout -q -enable $gColorRemapRangeLayout;"), Value::Bool(true));
    ok(&mut c, "radioButtonGrp -e -select 1 ColorRemapWidget; switchColorRemmapType();");
    assert_eq!(ok(&mut c, "frameLayout -q -enable $gColorRemapRangeLayout;"), Value::Bool(false));
    ok(&mut c, "radioButtonGrp -e -select 3 VisualMethodWidget; switchVisualMethod();");
    assert_eq!(ok(&mut c, "frameLayout -q -visible $gRayRemapLayout;"), Value::Bool(true));
    assert_eq!(ok(&mut c, "frameLayout -q -visible $gColorRemapLayout;"), Value::Bool(false));
    ok(&mut c, "radioButtonGrp -e -select 1 VisualMethodWidget; switchVisualMethod();");
    assert_eq!(ok(&mut c, "frameLayout -q -visible $gColorRemapLayout;"), Value::Bool(true));
}

#[test]
fn the_callback_keeps_the_settings_and_the_reset_clears_them() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "performVisualizeMetadataOptions(1);");
    ok(&mut c, "optionMenuGrp -e -select 2 streamToVisualizeWidget; switchStream(1);");
    ok(&mut c, "optionMenuGrp -e -select 2 memberListWidget; switchMember();");
    ok(&mut c, "radioButtonGrp -e -select 4 ColorRemapWidget;");
    ok(&mut c, "floatFieldGrp -e -value1 0.1 $gColorRemapLowerRangeWidget;");
    ok(&mut c, "floatFieldGrp -e -value1 0.9 $gColorRemapUpperRangeWidget;");
    ok(&mut c, "checkBoxGrp -e -value1 1 $gColorInterpolationWidget;");
    ok(&mut c, "visualizeMetadataCallback(0);");
    assert_eq!(text(&mut c, "optionVar -query metadataVisualCurrentStreamMember;"), "colors.colour.string");
    assert_eq!(int(&mut c, "optionVar -query metadataVisualAuto;"), 0);
    // Reset puts the factory options back and forgets the stream.
    ok(&mut c, "resetMetadataOptionBox();");
    assert_eq!(text(&mut c, "optionVar -query metadataVisualCurrentStreamMember;"), "");
    assert_eq!(text(&mut c, "optionVar -query metadataVisualMethod;"), "color");
}

#[test]
fn batch_run() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    run_batch_script();
}
