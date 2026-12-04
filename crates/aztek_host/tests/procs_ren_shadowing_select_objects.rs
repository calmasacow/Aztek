use aztek_host::Core;
use serde_json::Value;
fn ok(c:&mut Core, s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn selects_objects_shadowed_by_a_light() {
    let mut c=Core::new();
    ok(&mut c,"source RenShadowingSelectObjects;");
    ok(&mut c,"createNode pointLight -n shadowObjectLight; createNode mesh -n shadowObjectMesh;");
    ok(&mut c,"lightlink -make -light shadowObjectLight -object shadowObjectMesh;");
    ok(&mut c,"select -r shadowObjectLight; RenShadowingSelectObjects;");
    assert!(!ok(&mut c,"ls -selection;").as_array().unwrap().is_empty());
    ok(&mut c,"select -r shadowObjectLight; selectObjectsShadowedBy \"shadowObjectLight\";");
    assert!(!ok(&mut c,"ls -selection;").as_array().unwrap().is_empty());
}
