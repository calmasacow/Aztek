//! The open PBR page: the abbe and IOR sliders, the coat, transmission and subsurface texture rows and the page.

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
            (f.len() >= 4 && f[3] == "AEopenPBRSurfaceTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn pbr_node(c: &mut Core) {
    ok(
        c,
        "createNode transform -n pbr1; addAttr -ln base -at float pbr1; addAttr -ln baseColor -at double3 pbr1; addAttr -ln specularIOR -at float pbr1; addAttr -ln specularAbbe -at float pbr1; addAttr -ln specularTangent -at float3 pbr1; addAttr -ln coat -at bool pbr1; addAttr -ln coatRoughness -at float pbr1; addAttr -ln coatIOR -at float pbr1; addAttr -ln coatBump -at float3 pbr1; addAttr -ln coatTangent -at float3 pbr1; addAttr -ln transmission -at bool pbr1; addAttr -ln transmissionColor -at double3 pbr1; addAttr -ln transmissionDepth -at float pbr1; addAttr -ln subsurface -at bool pbr1; addAttr -ln subsurfaceColor -at double3 pbr1; addAttr -ln subsurfaceRadius -at double3 pbr1; setAttr pbr1.specularIOR 1.5; setAttr pbr1.specularAbbe 55; setAttr pbr1.coat 1; setAttr pbr1.transmission 1; setAttr pbr1.subsurface 1; select -r pbr1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEopenPBRSurfaceTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_numeric_rows_follow_the_shader() {
    let mut c = Core::new();
    ok(&mut c, "source AEopenPBRSurfaceTemplate;");
    pbr_node(&mut c);
    ok(&mut c, "window pbrWin; columnLayout pbrLayout; AEshaderIORNew(\"pbr1.specularIOR\"); AEshaderAbbeNew(\"pbr1.specularAbbe\");");
    ok(
        &mut c,
        "AEshaderNamedReplace(\"pbr1.specularIOR\"); AEshaderNamedReplace(\"pbr1.specularAbbe\");",
    );
    ok(&mut c, "deleteUI -window pbrWin;");
}

#[test]
fn the_texture_rows_and_page_build() {
    let mut c = Core::new();
    ok(&mut c, "source AEopenPBRSurfaceTemplate;");
    pbr_node(&mut c);
    ok(&mut c, "window pbrWin; columnLayout pbrLayout; AEshaderSSSNew(\"pbr1.subsurfaceColor\"); AEshaderCoatBumpNew(\"pbr1.coatBump\"); AEshaderCoatTangentNew(\"pbr1.coatTangent\"); AEshaderTangentNew(\"pbr1.specularTangent\");");
    ok(&mut c, "AEshaderSSSReplace(\"pbr1.subsurfaceColor\"); AEshaderCoatBumpReplace(\"pbr1.coatBump\"); AEshaderCoatTangentReplace(\"pbr1.coatTangent\"); AEshaderTangentReplace(\"pbr1.specularTangent\");");
    ok(
        &mut c,
        "AEopenPBRSurfaceOnAttrChanged(\"pbr1\"); AEopenPBRSurfaceTemplate(\"pbr1\");",
    );
    ok(&mut c, "deleteUI -window pbrWin;");
}

#[test]
fn a_bare_shader_builds() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source AEopenPBRSurfaceTemplate; createNode transform -n barePbr;",
    );
    ok(&mut c, "window pbrWin; columnLayout pbrLayout; AEopenPBRSurfaceTemplate(\"barePbr\"); AEopenPBRSurfaceOnAttrChanged(\"barePbr\");");
    ok(&mut c, "deleteUI -window pbrWin;");
}
