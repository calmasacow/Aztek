//! Surfaces > Birail 1, 2 and 3+: performBirail with its option box, the birail tool sheets and birailToolScript.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn count(c: &mut Core, ty: &str) -> usize {
    ok(c, &format!("ls -type {ty};")).as_array().map_or(0, |a| a.len())
}

fn reset(c: &mut Core) {
    for v in ["TransformMode", "TangentContinuityProfile1", "TangentContinuityProfile2", "BlendFactor", "Polygon"] {
        ok(c, &format!("optionVar -remove birail{v};"));
    }
}

const RAILS: &str = "curve -d 1 -p 0 0 0 -p 0 0 4 -n r1; curve -d 1 -p 2 0 0 -p 2 0 4 -n r2;";

#[test]
fn birail_commands_and_runs() {
    let mut c = Core::new();
    reset(&mut c);
    assert_eq!(
        ok(&mut c, "performBirail 2 1 \"\";"),
        json!("singleProfileBirailSurface -constructionHistory 1 -polygon 0 -transformMode 0 -tangentContinuityProfile1 0")
    );
    assert_eq!(
        ok(&mut c, "performBirail 2 2 \"\";"),
        json!("doubleProfileBirailSurface -constructionHistory 1 -polygon 0 -transformMode 0 -tangentContinuityProfile1 0 -tangentContinuityProfile2 0 -blendFactor 0.5")
    );
    assert!(ok(&mut c, "performBirail 2 3 \"\";").as_str().unwrap().starts_with("multiProfileBirailSurface"));

    ok(&mut c, RAILS);
    ok(&mut c, "curve -d 1 -p 0 0 0 -p 1 1 0 -p 2 0 0 -n p1; curve -d 1 -p 0 0 4 -p 1 1 4 -p 2 0 4 -n p2;");
    ok(&mut c, "curve -d 1 -p 0 0 2 -p 1 1 2 -p 2 0 2 -n p3;");
    ok(&mut c, "select -r p1 r1 r2; performBirail 0 1 \"\";");
    assert_eq!(count(&mut c, "singleProfileBirailSurface"), 1);
    assert_eq!(ok(&mut c, "ls -sl;").as_array().unwrap().len(), 1);
    ok(&mut c, "select -r p1 p2 r1 r2; performBirail 0 2 \"\";");
    assert_eq!(count(&mut c, "doubleProfileBirailSurface"), 1);
    ok(&mut c, "select -r p1 p3 p2 r1 r2; performBirail 0 3 \"\";");
    assert_eq!(count(&mut c, "multiProfileBirailSurface"), 1);
    assert!(c.mel_checked("select -r p1 r1; performBirail 0 1 \"\";").is_err());
    assert!(c.mel_checked("select -r p1 p2 r1 r2; performBirail 0 3 \"\";").is_err());

    // Through the tool script, as the menu runs it.
    ok(&mut c, "select -r p1 r1 r2; birailToolScript 0 1;");
    assert_eq!(count(&mut c, "singleProfileBirailSurface"), 2);
    reset(&mut c);
}

#[test]
fn birail_option_box_and_tool_sheets() {
    let mut c = Core::new();
    reset(&mut c);
    ok(&mut c, "performBirail 1 2 \"\";");
    ok(&mut c, "radioButtonGrp -e -sl 2 birailTransformControl; checkBoxGrp -e -v2 1 birailContinuityControl;");
    ok(&mut c, "floatSliderGrp -e -v 0.25 birailBlendFactorControl; birailCallback birailOptions 0 2 \"\";");
    assert_eq!(
        ok(&mut c, "performBirail 2 2 \"\";"),
        json!("doubleProfileBirailSurface -constructionHistory 1 -polygon 0 -transformMode 1 -tangentContinuityProfile1 0 -tangentContinuityProfile2 1 -blendFactor 0.25")
    );
    ok(&mut c, "birailSetup birailOptions 1 2 \"\";");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl birailTransformControl;"), json!(1));
    ok(&mut c, "birailVisibility birailOptions 1 0;");

    ok(&mut c, "birailToolScript 4 2;");
    assert_eq!(ok(&mut c, "currentCtx;"), json!("birailTwoProfileContext"));
    for n in 1..=3 {
        ok(&mut c, &format!("birail{n}Properties; birail{n}Values birailTwoProfileContext;"));
    }
    ok(&mut c, "birailCommonProperties \"\" 1 scriptCtx; birailCommonValues birailTwoProfileContext 1 scriptCtx;");
    reset(&mut c);
}
