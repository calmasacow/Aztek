//! The IK handle Attribute Editor page: the solver menu, the solver-dependent rows, the advanced twist rows and the
//! two world-up object fields.

use aztek_host::Core;
use serde_json::json;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn rig(c: &mut Core) {
    ok(c, "source AEikHandleTemplate;");
    ok(
        c,
        "string $j1 = `createNode joint -n ikJ1`; string $j2 = `createNode joint -n ikJ2`; parent ikJ2 ikJ1; \
         string $h[] = `ikHandle -startJoint ikJ1 -endEffector ikJ2 -name ikHandle1`; \
         window -title \"IK Handle\" ikTestWindow; formLayout ikTestForm;",
    );
}

#[test]
fn template_solver_menu_and_checks() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);

    ok(&mut c, "AEikHandleTemplate(\"ikHandle1\");");
    ok(&mut c, "AEikHandleSolverNew(\"ikHandle1.ikSolver\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -exists ikSolverOptionMenu;"), json!(true));
    assert!(int(&mut c, "optionMenuGrp -query -numberOfItems ikSolverOptionMenu;") > 0);
    ok(&mut c, "AEupdateSolverMenu(\"ikSolverOptionMenu\", \"ikHandle1\");");
    ok(&mut c, "AEikUpdateSolver(\"ikSolverOptionMenu\", \"ikHandle1\");");
    ok(&mut c, "AEikHandleSolverReplace(\"ikHandle1.ikSolver\");");

    ok(&mut c, "checkIKHandleIKBlendEnable(\"ikHandle1\"); checkIkHandleSolverEnable(\"ikHandle1\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -query -enable ikSolverOptionMenu;"), json!(true));
    ok(&mut c, "setAttr \"ikHandle1.ikBlend\" 0; checkIkHandleSolverEnable(\"ikHandle1\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -query -enable ikSolverOptionMenu;"), json!(false));
    ok(&mut c, "setAttr \"ikHandle1.ikBlend\" 1; checkIkHandleSolverEnable(\"ikHandle1\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -query -enable ikSolverOptionMenu;"), json!(true));
}

#[test]
fn world_up_fields_and_dimming() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);

    ok(&mut c, "AEikWorldUpObjectNew(\"ikHandle1.dWorldUpMatrix\");");
    assert_eq!(ok(&mut c, "textFieldGrp -exists AEikWorldUpObjectField;"), json!(true));
    ok(&mut c, "AEikWorldUpObjectReplace(\"ikHandle1.dWorldUpMatrix\");");
    ok(&mut c, "string $up[] = `spaceLocator -name worldUp`; textFieldGrp -edit -text \"worldUp\" AEikWorldUpObjectField; AEikWorldUpObjectControlProc(\"ikHandle1.dWorldUpMatrix\", \"AEikWorldUpObjectField\");");
    assert!(text(&mut c, "stringArrayToString(`listConnections \"ikHandle1.dWorldUpMatrix\"`, \",\");").contains("worldUp"));
    ok(&mut c, "updateIkWorldUpObject(\"ikHandle1\", \"ikHandle1.dWorldUpMatrix\", \"AEikWorldUpObjectField\");");
    assert_eq!(text(&mut c, "textFieldGrp -query -text AEikWorldUpObjectField;"), "worldUp");

    ok(&mut c, "AEikWorldUpObject2New(\"ikHandle1.dWorldUpMatrixEnd\");");
    assert_eq!(ok(&mut c, "textFieldGrp -exists AEikWorldUpObject2Field;"), json!(true));
    ok(&mut c, "AEikWorldUpObject2Replace(\"ikHandle1.dWorldUpMatrixEnd\");");

    ok(&mut c, "setStateIkWorldUpObject(\"ikHandle1\", 1, 0);");
    assert_eq!(ok(&mut c, "textFieldGrp -query -enable AEikWorldUpObjectField;"), json!(true));
    assert_eq!(ok(&mut c, "textFieldGrp -query -enable AEikWorldUpObject2Field;"), json!(false));
    ok(&mut c, "setStateIkWorldUpObject(\"ikHandle1\", 0, 1);");
    assert_eq!(ok(&mut c, "textFieldGrp -query -enable AEikWorldUpObjectField;"), json!(false));
    assert_eq!(ok(&mut c, "textFieldGrp -query -enable AEikWorldUpObject2Field;"), json!(true));

    ok(&mut c, "for ($type in {0,1,2,3,4,5,6,7}) { setAttr \"ikHandle1.dWorldUpType\" $type; worldUpTypeDimUI(\"ikHandle1\"); }");
    ok(&mut c, "for ($type in {0,1,2}) { setAttr \"ikHandle1.dTwistValueType\" $type; twistValueTypeDimUI(\"ikHandle1\"); }");
    ok(&mut c, "setAttr \"ikHandle1.dTwistControlEnable\" 1; twistControlDimUI(\"ikHandle1\");");
    ok(&mut c, "setAttr \"ikHandle1.dTwistControlEnable\" 0; twistControlDimUI(\"ikHandle1\");");
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/ae_ik_handle_template.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
