use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn property_values_and_setters_work() {
 let mut c=Core::new(); ok(&mut c,"source propModValues;");
 assert!(!ok(&mut c,"propModAnimCurveBuild(\"\");").as_str().unwrap_or("").is_empty());
 ok(&mut c,"propModAnimCurveSet \"curveA\"; propModAnimCurveParamSet \"curveB\";");
 assert_eq!(ok(&mut c,"optionVar -query propModAnimCurve;"),Value::String("curveA".into()));
 ok(&mut c,"propModDirCheckToVec 0 1; propModDirCheckToVec 1 1; propModDirCheckToVec 2 0;");
 assert_eq!(ok(&mut c,"optionVar -query propModDirection;"),Value::String("1,1,0".into()));
 ok(&mut c,"propModLinearDistToSlope 2.0; propModLinearDistToSlope 0.0;");
 assert_eq!(ok(&mut c,"optionVar -query propModLinearSlope;"),Value::from(1e6));
 ok(&mut c,"propModLinearParamCutoff 0 4.0; propModLinearParamCutoff 1 8.0; propModPowerCutoff 0 12.0; propModPowerCutoff 1 16.0; propModNurbsCurveSet \"curveN\";");
 assert_eq!(ok(&mut c,"optionVar -query propModLinearParamCutoff;"),Value::String("4,8".into()));
 assert_eq!(ok(&mut c,"optionVar -query propModPowerParamCutoff;"),Value::String("12,16".into()));
 ok(&mut c,"propModDimmer 3; propModDimmer 10; propModValues \"ctx\";");
 assert_eq!(ok(&mut c,"optionVar -query propModLastType;"),Value::Number(1.into()));
}
