//! The shared light Attribute Editor sections: the type line, the shadow groups, the exclusive-link switch and the
//! template.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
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
            (f.len() >= 4 && f[3] == "AElightCommon.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn light(c: &mut Core) -> String {
    ok(c, "source AElightCommon; pointLight -n key;");
    ok(c, "string $l[] = `ls -type pointLight`; $l[0];").as_str().unwrap().to_string()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AElightCommon;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_ray_trace_shadow_switch_reads_the_light() {
    let mut c = Core::new();
    let shape = light(&mut c);
    assert_eq!(ok(&mut c, &format!("checkUseRayTraceShadows(\"{shape}\");")), json!(1));
    ok(&mut c, &format!("setAttr {shape}.useRayTraceShadows 0;"));
    assert_eq!(ok(&mut c, &format!("checkUseRayTraceShadows(\"{shape}\");")), json!(0));
}

#[test]
fn the_type_line_and_menu_name_the_light() {
    let mut c = Core::new();
    let shape = light(&mut c);
    ok(&mut c, "window lightWin; columnLayout lightCol;");
    ok(&mut c, "AElightTypeNew(\"AElightTypeText\");");
    assert_eq!(ok(&mut c, "control -exists AElightTypeText;"), json!(true));
    assert_eq!(ok(&mut c, "optionMenu -exists AElightTypeMenu;"), json!(true));
    ok(&mut c, "optionMenu -edit -select 3 AElightTypeMenu;");
    ok(&mut c, &format!("AElightTypeCB(\"AElightTypeMenu\", \"{shape}\");"));
    assert_eq!(ok(&mut c, "optionVar -query AElightRequestedType;"), json!("pointLight"));
    ok(&mut c, &format!("AElightTypeReplace(\"AElightTypeText\");"));
}

#[test]
fn the_shadow_sections_and_template_are_laid_out() {
    let mut c = Core::new();
    let shape = light(&mut c);
    ok(&mut c, "window lightWin2; columnLayout lightCol2;");
    ok(&mut c, &format!("AElightCommon(\"{shape}\");"));
    let t = aztek_host::script_objects::take_template();
    let titles: Vec<String> = t
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    for wanted in ["Light Attributes", "Raytrace Shadow Attributes", "Depth Map Shadow Attributes"] {
        assert!(titles.iter().any(|t| t == wanted), "missing {wanted}: {titles:?}");
    }
    ok(&mut c, &format!("AElightCommonShadow1(\"{shape}\"); AElightCommonShadow2(\"{shape}\");"));
}

#[test]
fn exclusive_lighting_links_the_selection() {
    let mut c = Core::new();
    let shape = light(&mut c);
    ok(&mut c, "polyCube -n box; select -replace box;");
    ok(&mut c, &format!("AEmakeLightExclusive(\"{shape}.instObjGroups\");"));
    assert_eq!(ok(&mut c, "optionVar -query AElightExclusive;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query AElightExclusiveLight;"), json!(shape));
    ok(&mut c, &format!("AEreplaceLightExclusive(\"{shape}.instObjGroups\");"));
}
