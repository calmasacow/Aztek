use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn builds_shader_menus() {
 let mut c=Core::new(); ok(&mut c,"source buildShaderMenus;");
 ok(&mut c,"window smWin; menu -label \"Render\" smRoot; menuItem -label \"Shaders\" -subMenu true smItem; menu -label \"x\" smItemMenu;");
 ok(&mut c,"buildShaderMenus \"smItem\"; buildAssignShaderMenu \"smItemMenu\" \"smItem\" \"\";");
 ok(&mut c,"buildAssignFavouriteMenu \"smItemMenu\" \"smItem\"; buildAssignTemplateMenu \"smItemMenu\" \"smItem\";");
 ok(&mut c,"createAssignNewMaterialTemplate \"x\"; createAssignNewMaterialTreeLister \"x\"; refreshAssignNewMaterialTreeLister \"x\"; updateAssignShaderMenu; disconnectMaterial \"\";");
 assert_eq!(ok(&mut c,"checkHasMaterialAssigner();"),Value::Number(1.into()));
 assert_eq!(ok(&mut c,"checkHasSelectedComponents();"),Value::Number(0.into()));
}
