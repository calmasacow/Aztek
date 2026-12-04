use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn override_nodes_are_recorded() {
 let mut c=Core::new(); ok(&mut c,"source connectionOverrideUI;");
 ok(&mut c,"connectionOverrideNewNode \"materialOverride\";");
 let v=ok(&mut c,"optionVar -query connectionOverride_materialOverride;"); assert!(v.as_str().is_some());
 ok(&mut c,"connectionOverrideReplaceNode \"materialOverride\" \"\" \"mat1\";");
 assert_eq!(ok(&mut c,"optionVar -query connectionOverride_materialOverride;"),Value::String("mat1".into()));
 ok(&mut c,"materialOverrideNewNode \"m\"; materialOverrideReplaceNode \"m\" \"\" \"m1\"; shaderOverrideNewNode \"s\"; shaderOverrideReplaceNode \"s\" \"\" \"s1\"; materialTemplateOverrideNewNode \"t\"; materialTemplateOverrideReplaceNode \"t\" \"\" \"t1\";");
 ok(&mut c,"createNode transform -n overrideHost; materialOverrideAssignNew \"overrideHost\" \"m\"; shaderOverrideAssignNew \"overrideHost\" \"s\"; materialTemplateOverrideAssignNew \"overrideHost\" \"t\";");
 assert_eq!(ok(&mut c,"optionVar -query connectionOverride_m;"),Value::String("m1".into()));
}
