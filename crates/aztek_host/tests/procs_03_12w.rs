//! Surfaces > Untrim and Open/Close, Mesh > Transfer Attributes and Transfer Shading Sets: performUntrim,
//! performSurfaceClose, performTransferAttributes and performTransferShadingSets with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn clear(c: &mut Core) {
    let vars = ok(c, "optionVar -list;");
    for v in vars.as_array().unwrap() {
        let v = v.as_str().unwrap();
        if ["untrim", "closeSurface", "transferAttributes", "transferShadingSets"].iter().any(|p| v.starts_with(p)) {
            ok(c, &format!("optionVar -remove {v};"));
        }
    }
}

#[test]
fn surfaces() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performUntrim 2 \"\";"),
        json!("untrim -constructionHistory 1 -curveOnSurface 0 -untrimAll 1 -replaceOriginal 1")
    );
    assert_eq!(
        ok(&mut c, "performSurfaceClose 2 \"\";"),
        json!("closeSurface -constructionHistory 1 -replaceOriginal 1 -direction 0 -preserveShape 1 -blendBias 0.5 -blendKnotInsertion 0 -parameter 0.1")
    );
    ok(&mut c, "nurbsPlane -n np -u 2 -v 2; select -r np; performSurfaceClose 0 \"\";");
    assert_eq!(ok(&mut c, "getAttr np.formU;"), json!(2));
    assert!(c.mel_checked("select -cl; performUntrim 0 \"\";").is_err());

    ok(&mut c, "performUntrim 1 \"\"; checkBoxGrp -e -v1 1 untrimKeepOriginalControl; untrimCallback untrimOptions 0 \"\";");
    assert_eq!(ok(&mut c, "optionVar -q untrimKeepOriginal;"), json!(1));
    assert!(ok(&mut c, "performUntrim 2 \"\";").as_str().unwrap().ends_with("-replaceOriginal 0"));
    ok(&mut c, "untrimSetup untrimOptions 1 \"\";");
    ok(&mut c, "performSurfaceClose 1 \"\"; closeSurfaceVisibility closeSurfaceOptions 2 0;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable closeSurfaceBlendBiasControl;"), json!(true));
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable closeSurfaceParameterControl;"), json!(false));
    ok(&mut c, "closeSurfaceCallback closeSurfaceOptions 0 \"\"; closeSurfaceSetup closeSurfaceOptions 1 \"\";");
    clear(&mut c);
}

#[test]
fn transfer() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performTransferAttributes 2;"),
        json!("transferAttributes -transferPositions 0 -transferNormals 0 -transferUVs 2 -transferColors 2 -sampleSpace 0 -searchMethod 3 -flipUVs 0 -colorBorders 1")
    );
    ok(&mut c, "polyPlane -n src; polyPlane -n dst; polyEditUV -u 0.5 -v 0 src.map[*]; select -r src dst; performTransferAttributes 0;");
    assert_eq!(ok(&mut c, "polyEditUV -q dst.map[0];"), ok(&mut c, "polyEditUV -q src.map[0];"));
    assert!(c.mel_checked("select -r src; performTransferAttributes 0;").is_err());

    ok(&mut c, "performTransferAttributes 1; optionMenuGrp -e -select 5 transferAttributesSpaceMenu; transferAttributesCallback transferAttributesOptions 0;");
    assert_eq!(ok(&mut c, "optionVar -q transferAttributesSampleSpace;"), json!(5));
    assert_eq!(ok(&mut c, "radioButtonGrp -q -enable transferAttributesSearchRadio;"), json!(true));
    ok(&mut c, "transferAttributesRefresh;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -enable transferAttributesSearchRadio;"), json!(false));
    ok(&mut c, "transferAttributesSetUIFromOptionVars transferAttributesOptions 1;");
    assert_eq!(ok(&mut c, "optionMenuGrp -q -select transferAttributesSpaceMenu;"), json!(1));

    assert_eq!(ok(&mut c, "performTransferShadingSets 2;"), json!("transferShadingSets -sampleSpace 0 -searchMethod 1"));
    ok(&mut c, "sets -renderable true -empty -n redSG; sets -e -forceElement redSG src; select -r src dst; performTransferShadingSets 0;");
    let members = ok(&mut c, "sets -q redSG;");
    assert!(members.to_string().contains("dst"), "{members}");
    ok(&mut c, "performTransferShadingSets 1; radioButtonGrp -e -select 2 transferShadingSetsSpaceRadio; transferShadingSetsCallback transferShadingSetsOptions 0;");
    assert_eq!(ok(&mut c, "optionVar -q transferShadingSetsSampleSpace;"), json!(1));
    ok(&mut c, "transferShadingSetsSetUIFromOptionVars transferShadingSetsOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select transferShadingSetsSpaceRadio;"), json!(1));
    clear(&mut c);
}
