//! The render pass page: the pass type, channel count and frame buffer type menus, the AOV dimming and the page.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../parity/mel_procs.tsv"
    ))
    .unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "AErenderPassTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn pass_node(c: &mut Core) {
    ok(
        c,
        "createNode transform -n rp1; addAttr -ln passID -at string rp1; addAttr -ln numChannels -at long rp1; addAttr -ln frameBufferType -at long rp1; addAttr -ln useLocalSettings -at bool rp1; addAttr -ln useGpu -at bool rp1; addAttr -ln useShadingEngineThreshold -at bool rp1; addAttr -ln transparencyThreshold -at float rp1; setAttr -type \"string\" rp1.passID \"AO\"; setAttr rp1.numChannels 3; setAttr rp1.frameBufferType 512;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderPassTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_pass_type_menu_sets_the_attribute() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderPassTemplate;");
    pass_node(&mut c);
    ok(&mut c, "window rpWin; columnLayout rpLayout; AErenderPassTypesNew(\"rp1.passID\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -query -value TypeMenu;"), json!("Ambient Occlusion"));
    ok(&mut c, "optionMenuGrp -edit -value \"Depth\" TypeMenu;");
    let parent = ok(&mut c, "setParent -query;").as_str().unwrap().to_string();
    ok(&mut c, &format!("setPassIDAttr(\"{parent}|TypeMenu\", \"rp1.passID\");"));
    assert_eq!(ok(&mut c, "getAttr rp1.passID;"), json!("depth"));
    ok(&mut c, &format!("AErenderPassTypesReplace(\"rp1.passID\"); updateRenderPassTypesMenus(\"{parent}|TypeMenu\", \"rp1.passID\");"));
    ok(&mut c, "deleteUI -window rpWin;");
}

#[test]
fn the_channel_and_frame_buffer_menus_follow_the_pass() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderPassTemplate;");
    pass_node(&mut c);
    ok(&mut c, "window rpWin; columnLayout rpLayout; AEnumChannelsNew(\"rp1.numChannels\"); AEframeBufferTypesNew(\"rp1.frameBufferType\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -query -value numChannelsMenu;"), json!("3"));
    let parent = ok(&mut c, "setParent -query;").as_str().unwrap().to_string();
    ok(&mut c, &format!("setNumChannelsAttr(\"{parent}|numChannelsMenu\", \"rp1.numChannels\");"));
    ok(&mut c, &format!("setFrameBufferTypeAttr(\"{parent}|frameBufferTypesMenu\", \"rp1.frameBufferType\");"));
    assert_eq!(ok(&mut c, "getAttr rp1.frameBufferType;"), json!(512));
    ok(&mut c, "setAttr rp1.frameBufferType 1024;");
    ok(&mut c, &format!("updateframeBufferTypesMenus(\"{parent}|frameBufferTypesMenu\", \"rp1.frameBufferType\");"));
    assert_eq!(ok(&mut c, "optionMenuGrp -query -value frameBufferTypesMenu;"), json!("64 Bit Float"));
    ok(&mut c, &format!("AEnumChannelsReplace(\"rp1.numChannels\"); AEframeBufferTypesReplace(\"rp1.frameBufferType\"); updateNumChannelsMenus(\"{parent}|numChannelsMenu\", \"rp1.numChannels\");"));
    ok(&mut c, "deleteUI -window rpWin;");
}

#[test]
fn the_value_maps_and_array_insert_work() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderPassTemplate;");
    assert_eq!(ok(&mut c, "frameBufferTypeOptions_AttrToUI(1);"), json!("8 Bit Unsigned"));
    assert_eq!(ok(&mut c, "frameBufferTypeOptions_AttrToUI(512);"), json!("32 Bit Float"));
    assert_eq!(ok(&mut c, "frameBufferTypeOptions_UIToAttr(\"64 Bit Float\");"), json!(1024));
    assert_eq!(ok(&mut c, "frameBufferTypeOptions_UIToAttr(\"nonsense\");"), json!(4096));
    ok(&mut c, "int $a[] = {1, 2}; insertIntArray($a, 2); insertIntArray($a, 3);");
    assert_eq!(ok(&mut c, "size($a);"), json!(3));
}

#[test]
fn the_ao_parameters_dim_and_the_page_builds() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderPassTemplate;");
    pass_node(&mut c);
    ok(&mut c, "setAttr rp1.useLocalSettings 1; setAttr rp1.useGpu 0; setAttr rp1.useShadingEngineThreshold 1;");
    ok(&mut c, "AEAOPassAttrsActivate(\"rp1\"); AEThresholdAttrActivate(\"rp1\");");
    ok(&mut c, "window rpWin; columnLayout rpLayout; AErenderPassTemplate(\"rp1\");");
    ok(&mut c, "deleteUI -window rpWin;");
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/ae_render_pass_template.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn the_batch_script_runs() {
    run_batch_script();
}
