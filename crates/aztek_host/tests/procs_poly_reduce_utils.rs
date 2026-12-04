use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn reduce_options_and_command_work() {
 let mut c=Core::new(); ok(&mut c,"source polyReduceUtils;");
 ok(&mut c,"pr_setOptionVars(1, \"PolyReduce\", \"Poly Reduce\");");
 assert_eq!(ok(&mut c,"optionVar -query PolyReducepolyReduceTermination;"),Value::Number(0.into()));
 assert_eq!(ok(&mut c,"optionVar -query PolyReducepolyKeepQuadsWeight;"),Value::from(1.0));
 assert_eq!(ok(&mut c,"optionVar -query PolyReducepolyReduceSymmetryType;"),Value::Number(1.into()));
 ok(&mut c,"pr_OBUpdateQuadsWeight(\"\"); pr_OBUpdateSymmetryType(\"\"); pr_OBCheckBoxSliderEnable(\"\"); pr_OBCBSGrpSliderChanged(\"\"); pr_OBCBSGrpFieldChanged(\"\");");
 ok(&mut c,"window prWin; columnLayout prCol; pr_performOptions(\"PolyReduce\");");
 assert_eq!(ok(&mut c,"optionMenuGrp -exists symmetryType;"),Value::Bool(true));
 ok(&mut c,"floatSliderGrp -edit -value 0.5 polyKeepQuadsWeight; optionMenuGrp -edit -select 3 symmetryType; optionMenuGrp -edit -select 3 symmetryPlane; pr_performCallback(\"PolyReduce\"); pr_performSetup(\"prCol\", 0, \"PolyReduce\");");
 assert_eq!(ok(&mut c,"optionVar -query PolyReducepolyReduceSymmetryType;"),Value::Number(3.into()));
 let cmd=ok(&mut c,"pr_assembleCmd(\"PolyReduce\");"); let s=cmd.as_str().unwrap();
 assert!(s.starts_with("\"1\""));
 assert!(s.contains("\"1\",\"0\",\"0\""), "{s}");
}
