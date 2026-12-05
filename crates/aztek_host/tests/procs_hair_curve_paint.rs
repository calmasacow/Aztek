use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn hair_paint_options_and_values_work() {
 let mut c=Core::new(); ok(&mut c,"source hairCurvePaint;");
 ok(&mut c,"resetHairCurvePaintOptionVars(\"\");");
 assert_eq!(ok(&mut c,"optionVar -query hcPaintFollicleDensityU;"),Value::Number(20.into()));
 assert_eq!(ok(&mut c,"optionVar -query hcPaintPointsPerHair;"),Value::Number(6.into()));
 ok(&mut c,"createNode transform -n hairMeshT; createNode mesh -n hairMeshS -p hairMeshT; string $init = `initHairPaint(\"hairMeshS\")`;");
 let init=ok(&mut c,"$init;"); assert!(init.as_str().unwrap().contains("-grid 100 100"));
 ok(&mut c,"setHairPaintValue(0, 3, 0.75, 0.5, 0.5, 0.0, 0.0, 0.0);");
 assert_eq!(ok(&mut c,"getHairPaintValue(0, 3);"),Value::from(0.75));
 assert_eq!(ok(&mut c,"optionVar -query hcPaintFollicle_hairMeshTFollicle3;"),Value::Number(1.into()));
 ok(&mut c,"optionVar -stringValue hcPaintPaintMode \"Delete Follicles\"; setHairPaintValue(0, 3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);");
 assert_eq!(ok(&mut c,"getHairPaintValue(0, 3);"),Value::from(0.0));
 ok(&mut c,"finishHairPaint(0); hairCurvePaintCheckArray(); window hpWin; columnLayout hpCol; hairCurvePaintSetupUI(\"hpCol\"); hairCurvePaintEditorCallback(\"hpCol\"); cleanupHairPaint(\"ctx\");");
 assert_eq!(ok(&mut c,"optionVar -query hcPaintCleaned;"),Value::Number(1.into()));
}
