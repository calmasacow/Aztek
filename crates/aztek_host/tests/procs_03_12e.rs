//! Surfaces > Reverse Direction and Surfaces > Loft as actions and as tools: performSurfaceReverse with
//! reverseSurfaceToolScript, and performLoft with loftToolScript.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn remove(c: &mut Core, names: &[&str]) {
    for n in names {
        ok(c, &format!("optionVar -remove {n};"));
    }
}

const REV: &[&str] = &["reverseSurfaceDirection", "reverseSurfaceKeepOriginal", "reverseSurfaceEuc", "reverseSurfaceLac", "modelWithToolReverseSurface"];
const LOFT: &[&str] = &["loftUniform", "loftAutoReverse", "loftClose", "loftDegree", "loftSectionSpans", "loftPolygon", "loftEuc", "loftLac", "modelWithToolLoft"];

#[test]
fn reverse_surface_procedures() {
    let mut c = Core::new();
    remove(&mut c, REV);
    assert_eq!(ok(&mut c, "performSurfaceReverse 2 \"\";"), json!("reverseSurface -constructionHistory 1 -replaceOriginal 1 -direction 0"));
    ok(&mut c, "nurbsPlane -n rs; select -r rs; reverseSurfaceToolScript 0;");
    assert_eq!(ok(&mut c, "size(`ls -type reverseSurface`);"), json!(1));

    ok(&mut c, "performSurfaceReverse 1 \"\"; radioButtonGrp -e -sl 3 reverseSurfaceDirectionButtons; reverseSurfaceCallback reverseSurfaceOptions 0 \"\";");
    assert_eq!(ok(&mut c, "performSurfaceReverse 2 \"\";"), json!("reverseSurface -constructionHistory 1 -replaceOriginal 1 -direction 2"));
    ok(&mut c, "reverseSurfaceSetup reverseSurfaceOptions 1 \"\";");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl reverseSurfaceDirectionButtons;"), json!(1));

    ok(&mut c, "optionVar -iv modelWithToolReverseSurface 1; reverseSurfaceToolScript 4;");
    assert_eq!(ok(&mut c, "currentCtx;"), json!("reverseSurfaceContext"));
    assert!(c.mel_checked("select -cl; performSurfaceReverse 0 \"\";").is_err());
    remove(&mut c, REV);
}

#[test]
fn loft_procedures() {
    let mut c = Core::new();
    remove(&mut c, LOFT);
    assert_eq!(
        ok(&mut c, "performLoft 2 \"\";"),
        json!("loft -constructionHistory 1 -uniform 1 -close 0 -autoReverse 1 -degree 3 -sectionSpans 1 -range 0 -polygon 0 -reverseSurfaceNormals 1")
    );
    ok(&mut c, "circle -n lfA; circle -n lfB; move 0 0 2 lfB; circle -n lfC; move 0 0 4 lfC; select -r lfA lfB lfC; loftToolScript 0;");
    assert_eq!(ok(&mut c, "size(`ls -type loft`);"), json!(1));
    assert_eq!(ok(&mut c, "size(`ls -type nurbsSurface`);"), json!(1));

    ok(&mut c, "performLoft 1 \"\"; radioButtonGrp -e -sl 1 loftDegreeButtons; intSliderGrp -e -v 3 loftSpansSlider; checkBoxGrp -e -v2 1 loftReverseCloseBoxes;");
    ok(&mut c, "loftCallback loftOptions 0 \"\";");
    assert_eq!(
        ok(&mut c, "performLoft 2 \"\";"),
        json!("loft -constructionHistory 1 -uniform 1 -close 1 -autoReverse 1 -degree 1 -sectionSpans 3 -range 0 -polygon 0 -reverseSurfaceNormals 1")
    );
    ok(&mut c, "loftSetup loftOptions 1 \"\";");
    assert_eq!(ok(&mut c, "intSliderGrp -q -v loftSpansSlider;"), json!(1));

    ok(&mut c, "optionVar -iv modelWithToolLoft 1; loftToolScript 4;");
    assert_eq!(ok(&mut c, "currentCtx;"), json!("loftContext"));
    assert_eq!(ok(&mut c, "scriptCtx -q -fcs loftContext;"), json!("loftToolScript 0"));
    assert!(c.mel_checked("select -cl; performLoft 0 \"\";").is_err());
    remove(&mut c, LOFT);
}
