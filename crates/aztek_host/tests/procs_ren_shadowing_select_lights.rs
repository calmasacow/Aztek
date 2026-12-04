use aztek_host::Core;
use serde_json::Value;
fn ok(c:&mut Core, s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn selects_lights_that_shadow_an_object() {
    let mut c=Core::new();
    ok(&mut c,"source RenShadowingSelectLights;");
    ok(&mut c,"createNode pointLight -n shadowLightA; createNode mesh -n shadowMeshA;");
    ok(&mut c,"lightlink -make -light shadowLightA -object shadowMeshA;");
    ok(&mut c,"select -r shadowMeshA; RenShadowingSelectLights;");
    assert!(!ok(&mut c,"ls -selection;").as_array().unwrap().is_empty());
    ok(&mut c,"select -r shadowLightA; selectLightsShadowing \"shadowMeshA\";");
    assert!(!ok(&mut c,"ls -selection;").as_array().unwrap().is_empty());
}
