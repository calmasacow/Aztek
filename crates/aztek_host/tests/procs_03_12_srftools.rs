//! Surfaces > Boundary and Surfaces > Square as tools: boundaryToolScript and squareSrfToolScript.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn boundary_and_square_tool_scripts() {
    let mut c = Core::new();
    for (kind, perf) in [("boundary", "performBoundary"), ("squareSrf", "performSquareSrf")] {
        let cap = format!("{}{}", kind[..1].to_uppercase(), &kind[1..]);
        ok(&mut c, &format!("optionVar -remove {kind}NumCurves; optionVar -remove {kind}Euc; optionVar -remove {kind}Lac;"));
        ok(&mut c, &format!("optionVar -iv modelWithTool{cap} 0;"));
        assert_eq!(ok(&mut c, &format!("{kind}ToolScript 2;")), ok(&mut c, &format!("{perf} 2 \"\";")));
        ok(&mut c, &format!("optionVar -iv modelWithTool{cap} 1; {kind}ToolScript 4;"));
        let ctx = format!("{kind}Context");
        assert_eq!(ok(&mut c, "currentCtx;"), json!(ctx));
        ok(&mut c, &format!("{kind}4curves 3 {ctx};"));
        assert_eq!(ok(&mut c, &format!("optionVar -q {kind}NumCurves;")), json!(3));
        ok(&mut c, &format!("{kind}AutoComplete 0 {ctx};"));
        assert_eq!(ok(&mut c, &format!("optionVar -q {kind}Lac;")), json!(0));
        assert_eq!(ok(&mut c, &format!("scriptCtx -q -lastAutoComplete {ctx};")), json!(false));
        ok(&mut c, &format!("{kind}ToolSetup 1 {ctx}; {kind}Properties; {kind}Values {ctx};"));
        assert_eq!(ok(&mut c, &format!("optionVar -q {kind}NumCurves;")), json!(4));
        ok(&mut c, &format!("optionVar -remove modelWithTool{cap}; optionVar -remove {kind}NumCurves; optionVar -remove {kind}Euc; optionVar -remove {kind}Lac;"));
    }
    // Run as the menu runs it.
    ok(&mut c, "curve -d 1 -p 0 0 0 -p 2 0 0 -n q1; curve -d 1 -p 2 0 0 -p 2 0 2 -n q2;");
    ok(&mut c, "curve -d 1 -p 2 0 2 -p 0 0 2 -n q3; curve -d 1 -p 0 0 2 -p 0 0 0 -n q4;");
    ok(&mut c, "select -r q1 q2 q3 q4; boundaryToolScript 0;");
    assert_eq!(ok(&mut c, "ls -type boundary;").as_array().unwrap().len(), 1);
}

#[test]
fn arc_and_pencil_tool_scripts() {
    let mut c = Core::new();
    for (script, ctx_cmd, ctx) in [
        ("threePointArcToolScript", "threePointArcCtx", "threePointArcContext"),
        ("twoPointArcToolScript", "twoPointArcCtx", "twoPointArcContext"),
        ("curveSketchToolScript", "curveSketchCtx", "curveSketchContext"),
    ] {
        assert_eq!(ok(&mut c, &format!("{script} 4;")), json!(ctx));
        assert_eq!(ok(&mut c, "currentCtx;"), json!(ctx));
        assert_eq!(ok(&mut c, &format!("{ctx_cmd} -exists {ctx};")), json!(true));
        // A second time the context is reused.
        assert_eq!(ok(&mut c, &format!("{script} 4;")), json!(ctx));
    }
}
