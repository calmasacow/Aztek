//! Skin > Bake Deformers to Skin Weights: performBakeDeformer with its option box.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const VARS: &[&str] = &[
    "bakeDeformerSrcSkeleton", "bakeDeformerSrcMesh", "bakeDeformerDstSkeleton", "bakeDeformerDstMesh", "bakeDeformerMaxInfluences",
    "bakeDeformerSmoothWeights", "bakeDeformerPruneWeights", "bakeDeformerCustomRange", "bakeDeformerStart", "bakeDeformerEnd",
];

#[test]
fn bake_deformer() {
    let mut c = Core::new();
    for v in VARS {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
    assert_eq!(ok(&mut c, "select -cl; performBakeDeformer 2;"), json!("bakeDeformer -maxInfluences 4 -smoothWeights 0 -pruneWeights 0"));
    assert!(c.mel_checked("select -cl; performBakeDeformer 0;").is_err());
    ok(&mut c, "select -cl; joint -n s1 -p 0 0 0; joint -n s2 -p 0 2 0; joint -n s3 -p 0 4 0;");
    ok(&mut c, "polyCube -n boxS -h 4 -sy 4; move 0 2 0 boxS; makeIdentity -a 1 boxS; skinCluster -tsb s1 s2 s3 boxS;");
    ok(&mut c, "select -r s1 boxS;");
    assert_eq!(ok(&mut c, "performBakeDeformer 2;"), json!("bakeDeformer -srcSkeletonName s1 -srcMeshName boxS -maxInfluences 4 -smoothWeights 0 -pruneWeights 0"));
    assert_eq!(ok(&mut c, "assembleBakeRangeOfMotionCmd;"), json!("bakeDeformer -srcSkeletonName s1 -bakeRangeOfMotion"));
    ok(&mut c, "performBakeDeformer 0;");
    assert_eq!(ok(&mut c, "skinCluster -q -inf boxS;").as_array().unwrap().len(), 3);

    ok(&mut c, "select -cl; joint -n r1 -p 10 0 0; joint -n r2 -p 10 2 0; select -r r1;");
    ok(&mut c, "performBakeDeformer 1;");
    ok(&mut c, "bakeDeformerCallback_srcButton;");
    assert_eq!(ok(&mut c, "textFieldButtonGrp -q -text bakeDeformerSrcSkeletonControl;"), json!("r1"));
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable bakeDeformerRangeControl;"), json!(false));
    ok(&mut c, "checkBoxGrp -e -v1 1 bakeDeformerCustomRangeControl; bakeDeformerCallback_rangeOfMotionChanged;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable bakeDeformerRangeControl;"), json!(true));
    ok(&mut c, "bakeDeformerCallback_bakeRangeOfMotion bakeDeformerOptions;");
    assert_eq!(ok(&mut c, "keyframe -q -keyframeCount r2.rz;"), json!(13));
    ok(&mut c, "intSliderGrp -e -value 2 bakeDeformerMaxInfluencesControl; textFieldButtonGrp -e -text boxS bakeDeformerSrcMeshControl;");
    ok(&mut c, "bakeDeformerCallback bakeDeformerOptions 0;");
    assert_eq!(
        ok(&mut c, "select -cl; performBakeDeformer 2;"),
        json!("bakeDeformer -srcSkeletonName r1 -srcMeshName boxS -maxInfluences 2 -smoothWeights 0 -pruneWeights 0 -customRangeOfMotion \"1:40\"")
    );
    ok(&mut c, "select -r s1 boxS; bakeDeformerCallback_dstButton;");
    assert_eq!(ok(&mut c, "textFieldButtonGrp -q -text bakeDeformerDstMeshControl;"), json!("boxS"));
    ok(&mut c, "bakeDeformerSetup bakeDeformerOptions 1;");
    assert_eq!(ok(&mut c, "textFieldButtonGrp -q -text bakeDeformerSrcSkeletonControl;"), json!(""));
    for v in VARS {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
}
