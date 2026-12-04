use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn uv_controls_and_mesh_queries_work() {
 let mut c=Core::new(); ok(&mut c,"source uvControlUtils;");
 ok(&mut c,"createNode transform -n uvMeshT; createNode mesh -n uvMeshS -p uvMeshT; optionVar -stringValue uvSets_uvMeshS \"map1,uvSet1\";");
 let mut sets=ok(&mut c,"string $s[]; uvsListPolyUvSets(\"uvMeshS\", $s); $s;");
 assert_eq!(sets.as_array().unwrap().len(),2);
 assert_eq!(ok(&mut c,"uvsIsDynPoly(\"uvMeshS\", \"goal\", 0);"),Value::Number(1.into()));
 ok(&mut c,"string $nodes[]; uvsFindDynPoly(\"uvMeshS\", \"goal\", 0, $nodes);");
 assert_eq!(ok(&mut c,"$nodes[0];"),Value::String("uvMeshS".into()));
 ok(&mut c,"createNode particle -n uvParticle; window uvCtlWin; columnLayout uvCtlCol; string $ctrl = uvsControl(\"create\", \"uvParticle\", \"goal\", 0, \"uvGoalMenu\");");
 let ctrl=ok(&mut c,"$ctrl;"); assert!(!ctrl.as_str().unwrap_or("").is_empty(), "ctrl={ctrl:?}"); assert_eq!(ok(&mut c,"optionMenuGrp -exists uvGoalMenu;"),Value::Bool(true), "ctrl={ctrl:?}");
 ok(&mut c,"uvsDimControl(\"uvParticle\", \"goal\", 1, \"uvGoalMenu\"); uvsChangeUvSet(\"uvMeshS\", \"goal\", \"goalUvSetName\", 1, 0, \"uvSet1\"); uvsRefreshMenu(\"uvMeshS\", \"goal\", \"goalUvSetName\", 1, 0, \"uvGoalMenu\");");
 assert_eq!(ok(&mut c,"uvsFindCurUvSet(\"uvMeshS\", \"goalUvSetName\", 1, 0);"),Value::String("uvSet1".into()));
 ok(&mut c,"uvsChangeUvSet(\"uvMeshS\", \"goal\", \"goalUvSetName\", 1, 0, \"Use Current UV Set\");");
}
