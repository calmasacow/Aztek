//! The surface sampling procedures: size rounding, the bounding radius, the source and target lists and their rows,
//! the search envelope link, and keeping the width and height in step while the aspect ratio is locked.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn sizes_round_to_a_power_of_two() {
    let mut c = Core::new();
    ok(&mut c, "source performSurfaceSampling;");
    for (size, want) in [(0, 0), (1, 1), (3, 4), (5, 4), (48, 64), (1024, 1024), (1500, 1024)] {
        assert_eq!(ok(&mut c, &format!("surfaceSamplingMakePowerOfTwo {size};")), json!(want), "{size}");
    }
}

#[test]
fn the_bounding_radius_comes_from_the_shape() {
    let mut c = Core::new();
    ok(&mut c, "source performSurfaceSampling; polyCube -n radiusCube;");
    let radius = ok(&mut c, "surfaceSamplingBoundingRadius \"radiusCubeShape\";").as_f64().unwrap();
    assert!(radius > 0.5 && radius < 2.0, "{radius}");
    // The radius is the shape's own, so scaling the transform leaves it alone.
    ok(&mut c, "scale 2 2 2 radiusCube;");
    let same = ok(&mut c, "surfaceSamplingBoundingRadius \"radiusCubeShape\";").as_f64().unwrap();
    assert!((same - radius).abs() < 1e-6, "{same} {radius}");
}

#[test]
fn the_lists_hold_one_entry_per_path() {
    let mut c = Core::new();
    ok(&mut c, "source performSurfaceSampling; polyCube -n one; polyCube -n two;");
    ok(&mut c, "surfaceSamplingAddTargets \"one\" 0;");
    assert_eq!(ok(&mut c, "global int $surfaceSamplingTargetListSize; $surfaceSamplingTargetListSize;"), json!(1));
    assert_eq!(ok(&mut c, "surfaceSamplingField 0 \"targetpath\";"), json!("oneShape"));

    ok(&mut c, "surfaceSamplingAddTargets \"one\" 1;");
    assert_eq!(ok(&mut c, "global int $surfaceSamplingTargetListSize; $surfaceSamplingTargetListSize;"), json!(1));

    ok(&mut c, "surfaceSamplingAddSource \"two\" 0;");
    assert_eq!(ok(&mut c, "global int $surfaceSamplingSourceListSize; $surfaceSamplingSourceListSize;"), json!(1));
    assert_eq!(ok(&mut c, "surfaceSamplingField 0 \"sourcepath\";"), json!("twoShape"));

    // A path can be a source or a target, not both.
    ok(&mut c, "surfaceSamplingAddTargets \"two\" 0;");
    assert_eq!(ok(&mut c, "global int $surfaceSamplingSourceListSize; $surfaceSamplingSourceListSize;"), json!(0));
    assert_eq!(ok(&mut c, "global int $surfaceSamplingTargetListSize; $surfaceSamplingTargetListSize;"), json!(2));

    ok(&mut c, "surfaceSamplingRemoveTarget 0;");
    assert_eq!(ok(&mut c, "global int $surfaceSamplingTargetListSize; $surfaceSamplingTargetListSize;"), json!(1));
    assert_eq!(ok(&mut c, "surfaceSamplingField 0 \"targetpath\";"), json!("twoShape"));

    ok(&mut c, "surfaceSamplingRemoveTargetByPath \"twoShape\";");
    assert_eq!(ok(&mut c, "global int $surfaceSamplingTargetListSize; $surfaceSamplingTargetListSize;"), json!(0));
}

#[test]
fn a_parent_adds_its_mesh_children() {
    let mut c = Core::new();
    ok(&mut c, "source performSurfaceSampling; polyCube -n parentCube; group -n holder parentCube;");
    ok(&mut c, "surfaceSamplingAddTargets \"holder\" 0;");
    assert_eq!(ok(&mut c, "global int $surfaceSamplingTargetListSize; $surfaceSamplingTargetListSize;"), json!(1));
    assert_eq!(ok(&mut c, "surfaceSamplingField 0 \"targetpath\";"), json!("parentCubeShape"));
}

#[test]
fn a_selected_mesh_becomes_the_search_envelope() {
    let mut c = Core::new();
    ok(&mut c, "source performSurfaceSampling; polyCube -n targetCube; polyCube -n envelopeCube;");
    ok(&mut c, "surfaceSamplingAddTargets \"targetCube\" 0;");
    ok(&mut c, "select -r envelopeCube; surfaceSamplingSetEnvelopeFromSelection 0;");
    assert_eq!(ok(&mut c, "attributeExists surfaceSamplingEnvelope envelopeCubeShape;"), json!(1));
    let link = ok(&mut c, "listConnections -plugs true -source true -destination false envelopeCubeShape.surfaceSamplingEnvelope;");
    assert!(link.to_string().contains("targetCubeShape.message"), "{link}");
}

#[test]
fn the_aspect_lock_keeps_both_sizes() {
    let mut c = Core::new();
    ok(&mut c, "source performSurfaceSampling; window samplingSizes;");
    ok(&mut c, "checkBoxGrp surfaceSamplingAspectRatioChkBox0;");
    ok(&mut c, "intSliderGrp -min 1 -max 4096 -value 100 surfaceSamplingWidthField0;");
    ok(&mut c, "intSliderGrp -min 1 -max 4096 -value 50 surfaceSamplingHeightField0;");
    ok(&mut c, "checkBoxGrp -edit -value1 1 surfaceSamplingAspectRatioChkBox0;");
    ok(&mut c, "surfaceSamplingLockAspectRatioCmd 1 0;");
    ok(&mut c, "surfaceSamplingChangeYResolutionDragCmd 60 0;");
    assert_eq!(ok(&mut c, "intSliderGrp -q -value surfaceSamplingHeightField0;"), json!(64));
    assert_eq!(ok(&mut c, "intSliderGrp -q -value surfaceSamplingWidthField0;"), json!(128));

    ok(&mut c, "intSliderGrp -edit -value 80 surfaceSamplingWidthField0;");
    ok(&mut c, "surfaceSamplingChangeXResolutionChCmd 80 0;");
    assert_eq!(ok(&mut c, "intSliderGrp -q -value surfaceSamplingHeightField0;"), json!(40));

    ok(&mut c, "surfaceSamplingChangeXResolutionDragCmd 70 0;");
    assert_eq!(ok(&mut c, "intSliderGrp -q -value surfaceSamplingWidthField0;"), json!(64));
    assert_eq!(ok(&mut c, "intSliderGrp -q -value surfaceSamplingHeightField0;"), json!(32));
    ok(&mut c, "intSliderGrp -edit -value 48 surfaceSamplingHeightField0;");
    ok(&mut c, "surfaceSamplingChangeYResolutionChCmd 48 0;");
    assert_eq!(ok(&mut c, "intSliderGrp -q -value surfaceSamplingWidthField0;"), json!(96));
}
