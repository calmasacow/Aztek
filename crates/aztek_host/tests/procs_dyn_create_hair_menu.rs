use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn hair_menu_and_submenus_build() {
 let mut c=Core::new(); ok(&mut c,"source DynCreateHairMenu;");
 ok(&mut c,"window hairWin; menu -label \"Hair\" hairMenu; DynCreateHairMenu \"hairMenu\";");
 assert!(ok(&mut c,"optionVar -query dynHairMenuItems;").as_i64().unwrap() > 10);
 assert_eq!(ok(&mut c,"$gDynHairMenuBuilt;"),Value::String("1".into()));
 ok(&mut c,"menu -label \"Assign\" assignMenu; HairAssignHairSystemMenu \"assignMenu\"; menu -label \"Display\" displayMenu; HairDisplayMenu \"displayMenu\";");
 ok(&mut c,"menu -label \"Start\" startMenu; HairStartPositionMenu \"startMenu\"; menu -label \"Rest\" restMenu; HairRestPositionMenu \"restMenu\";");
 ok(&mut c,"menu -label \"Constraint\" constraintMenu; HairCreateConstraintMenu \"constraintMenu\"; menu -label \"Convert\" convertMenu; HairConvertSelectionMenu \"convertMenu\";");
 ok(&mut c,"menu -label \"Classic\" classicMenu; HairClassicMenu \"classicMenu\"; assignNewHairSystem;");
 assert_eq!(ok(&mut c,"size(`ls -type hairSystem`);"),Value::from(0));
 ok(&mut c,"createNode follicle -n hairFollicle; select -r hairFollicle; assignNewHairSystem;");
 assert_eq!(ok(&mut c,"size(`ls -type hairSystem`);"),Value::from(1));
}
