//! The Python API 1.0 MFnCamera: where a camera is and looks, its film back, the frustums it makes and the depth of
//! field it renders with, all read back from and written to the camera node.

use std::ffi::{CStr, CString};

use aztek_host::*;
use serde_json::Value;

fn log() -> Vec<(i64, String)> {
    let p = aztek_take_log();
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    aztek_free(p);
    let v: Value = serde_json::from_str(&s).unwrap();
    v.as_array().unwrap().iter().map(|l| (l["kind"].as_i64().unwrap(), l["text"].as_str().unwrap().to_string())).collect()
}

fn expect(src: &str, want: &[&str]) {
    log();
    let c = CString::new(src).unwrap();
    aztek_python(c.as_ptr());
    let l = log();
    let errors: Vec<&String> = l.iter().filter(|(k, _)| *k == 2).map(|(_, t)| t).collect();
    assert!(errors.is_empty(), "Python failed:\n{}\nrunning:\n{src}", errors.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    let got: Vec<String> = l.into_iter().filter(|(k, _)| *k == 3).map(|(_, t)| t).collect();
    assert_eq!(got, want, "running:\n{src}");
}

fn fresh() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
}

fn a_camera_is_a_dag_node() {
    fresh();
    expect(
        r#"
n = om.MFnCamera().create()
print(n.apiType() == om.MFn.kTransform)
cmds.camera(n="shot")
sel = om.MSelectionList(); sel.add("shot"); dp = om.MDagPath(); sel.getDagPath(0, dp)
f = om.MFnCamera(dp)
print(f.className(), f.name(), f.typeName(), f.fullPathName())
print(isinstance(f, om.MFnCamera), f.type() == om.MFn.kTransform)
print(f.kFillFilmFit, f.kHorizontalFilmFit, f.kVerticalFilmFit, f.kOverscanFilmFit, f.kInvalid, f.kRotateTranslate, f.kTranslateRotate)
elsewhere = om.MFnCamera()
print(elsewhere.setObject(dp) is None, elsewhere.name())
"#,
        &[
            "True",
            "MFnCamera shot transform |shot",
            "True True",
            "0 1 2 3 4 0 1",

            "True shot",
        ],
    );
}

fn position_and_aim() {
    fresh();
    expect(
        r#"
import math
cmds.camera(n="look")
sel = om.MSelectionList(); sel.add("look"); dp = om.MDagPath(); sel.getDagPath(0, dp)
f = om.MFnCamera(dp)
print(f.eyePoint(), f.viewDirection(), f.upDirection(), f.rightDirection())
print(round(f.centerOfInterestPoint().z, 4))
f.set(om.MPoint(1, 2, 3), om.MVector(0, 0, -1), om.MVector(0, 1, 0), math.radians(60), 1.5)
print(f.eyePoint(om.MSpace.kWorld), f.viewDirection(om.MSpace.kWorld), f.upDirection(om.MSpace.kWorld), f.rightDirection(om.MSpace.kWorld))
print(round(math.degrees(f.horizontalFieldOfView()), 3), round(f.aspectRatio(), 4), round(f.centerOfInterestPoint(om.MSpace.kWorld).z, 3))
f.setEyePoint(om.MPoint(5, 5, 5), om.MSpace.kWorld)
f.setCenterOfInterestPoint(om.MPoint(5, 5, 10), om.MSpace.kWorld)
print(f.eyePoint(om.MSpace.kWorld), round(f.centerOfInterest(), 3), f.centerOfInterestPoint(om.MSpace.kWorld))
cmds.camera(n="other")
s2 = om.MSelectionList(); s2.add("other"); d2 = om.MDagPath(); s2.getDagPath(0, d2)
print(f.hasSamePerspective(d2), f.hasSamePerspective(dp))
g = om.MFnCamera(d2)
g.copyViewFrom(dp)
print(g.eyePoint(om.MSpace.kWorld), round(math.degrees(g.horizontalFieldOfView()), 3))
print(f.hasSamePerspective(d2))
"#,
        &[
            "(0, 0, 0, 1) (-0, -0, -1) (0, 1, 0) (1, 0, 0)",
            "-5.0",
            "(1, 2, 3, 1) (-0, -0, -1) (0, 1, 0) (1, 0, 0)",
            "60.0 1.5 -2.0",
            "(5, 5, 5, 1) 5.0 (5, 5, 0, 1)",
            "False True",
            "(5, 5, 5, 1) 60.0",
            "True",
        ],
    );
}

fn film_back_and_frustums() {
    fresh();
    expect(
        r#"
import math
cmds.camera(n="lens")
sel = om.MSelectionList(); sel.add("lens"); dp = om.MDagPath(); sel.getDagPath(0, dp)
f = om.MFnCamera(dp)
print(f.setFocalLength(50.0) is None, round(f.focalLength(), 3))
print(round(math.degrees(f.horizontalFieldOfView()), 3), round(math.degrees(f.verticalFieldOfView()), 3))
f.setHorizontalFieldOfView(math.radians(45))
print(round(math.degrees(f.horizontalFieldOfView()), 3), round(f.focalLength(), 3))
f.setVerticalFieldOfView(math.radians(30))
print(round(math.degrees(f.verticalFieldOfView()), 3))
f.setHorizontalFilmAperture(1.5); f.setVerticalFilmAperture(1.0)
print(round(f.horizontalFilmAperture(), 3), round(f.verticalFilmAperture(), 3), round(f.aspectRatio(), 3))
f.setAspectRatio(2.0)
print(round(f.aspectRatio(), 3), round(f.verticalFilmAperture(), 3))
print(f.isVerticalLock())
f.setVerticalLock(True)
print(f.isVerticalLock(), f.setAspectRatio(1.5) is None, round(f.aspectRatio(), 3), round(f.verticalFilmAperture(), 3))
f.setVerticalLock(False); f.setAspectRatio(1.5)
lo = om.MScriptUtil(); hi = om.MScriptUtil()
f.getFilmApertureLimits(lo.asDoublePtr(), hi.asDoublePtr())
print(round(om.MScriptUtil.getDouble(lo.asDoublePtr()), 4), round(om.MScriptUtil.getDouble(hi.asDoublePtr()), 1))
h = om.MScriptUtil(); v = om.MScriptUtil()
f.getPortFieldOfView(1920, 1080, h.asDoublePtr(), v.asDoublePtr())
print(round(math.degrees(om.MScriptUtil.getDouble(h.asDoublePtr())), 3), round(math.degrees(om.MScriptUtil.getDouble(v.asDoublePtr())), 3))
ax = om.MScriptUtil(); ay = om.MScriptUtil(); ox = om.MScriptUtil(); oy = om.MScriptUtil()
f.getViewParameters(16/9.0, ax.asDoublePtr(), ay.asDoublePtr(), ox.asDoublePtr(), oy.asDoublePtr())
print(round(om.MScriptUtil.getDouble(ax.asDoublePtr()), 4), round(om.MScriptUtil.getDouble(ay.asDoublePtr()), 4))
l = om.MScriptUtil(); r = om.MScriptUtil(); bt = om.MScriptUtil(); tp = om.MScriptUtil()
f.getViewingFrustum(16/9.0, l.asDoublePtr(), r.asDoublePtr(), bt.asDoublePtr(), tp.asDoublePtr())
print(round(om.MScriptUtil.getDouble(l.asDoublePtr()), 4), round(om.MScriptUtil.getDouble(r.asDoublePtr()), 4), round(om.MScriptUtil.getDouble(bt.asDoublePtr()), 4), round(om.MScriptUtil.getDouble(tp.asDoublePtr()), 4))
f.getRenderingFrustum(16/9.0, l.asDoublePtr(), r.asDoublePtr(), bt.asDoublePtr(), tp.asDoublePtr())
print(round(om.MScriptUtil.getDouble(l.asDoublePtr()), 4), round(om.MScriptUtil.getDouble(r.asDoublePtr()), 4))
pts = om.MPointArray()
print(f.getFilmFrustum(10.0, pts) is None, pts.length(), round(pts[0].x, 4), round(pts[1].x, 4), round(pts[0].z, 4))
f.getFilmFrustum(10.0, ax.asDoublePtr(), ay.asDoublePtr(), ox.asDoublePtr(), oy.asDoublePtr())
print(round(om.MScriptUtil.getDouble(ax.asDoublePtr()), 4), round(om.MScriptUtil.getDouble(ay.asDoublePtr()), 4))
f.setFilmFit(2); f.setFilmFitOffset(0.1); f.setOverscan(1.2)
print(f.filmFit(), round(f.filmFitOffset(), 3), round(f.overscan(), 3))
f.setHorizontalFilmOffset(0.1); f.setVerticalFilmOffset(-0.1)
print(round(f.horizontalFilmOffset(), 3), round(f.verticalFilmOffset(), 3))
f.setPanZoomEnabled(True); f.setRenderPanZoom(True); f.setHorizontalPan(0.2); f.setVerticalPan(-0.2); f.setZoom(2.0)
print(f.panZoomEnabled(), f.renderPanZoom(), round(f.horizontalPan(), 3), round(f.verticalPan(), 3), round(f.zoom(), 3))
f.setShakeEnabled(True); f.setHorizontalShake(0.1); f.setVerticalShake(0.2); f.setShakeOverscanEnabled(True); f.setShakeOverscan(1.1)
print(f.shakeEnabled(), round(f.horizontalShake(), 3), round(f.verticalShake(), 3), f.shakeOverscanEnabled(), round(f.shakeOverscan(), 3))
f.setStereoHITEnabled(True); f.setStereoHIT(0.3)
print(f.stereoHITEnabled(), round(f.stereoHIT(), 3))
f.setLensSqueezeRatio(2.0); print(round(f.lensSqueezeRatio(), 3))
"#,
        &[
            "True 50.0",
            "39.598 26.991",
            "45.0 43.456",
            "30.0",
            "1.5 1.0 1.5",
            "2.0 0.75",
            "False",
            "True True 1.5 0.75",
            "0.0001 1000000.0",
            "35.388 20.347",
            "1.125 0.6328",
            "-0.5625 0.5625 -0.3164 0.3164",
            "-0.5625 0.5625",
            "True 4 -3.1903 3.1903 -10.0",
            "6.3806 4.2537",
            "2 0.1 1.2",
            "0.1 -0.1",
            "True True 0.2 -0.2 2.0",
            "True 0.1 0.2 True 1.1",
            "True 0.3",
            "2.0",
        ],
    );
}

fn clipping_projection_and_depth_of_field() {
    fresh();
    expect(
        r#"
cmds.camera(n="gate")
sel = om.MSelectionList(); sel.add("gate"); dp = om.MDagPath(); sel.getDagPath(0, dp)
f = om.MFnCamera(dp)
f.setNearClippingPlane(0.5); f.setFarClippingPlane(500.0)
print(round(f.nearClippingPlane(), 3), round(f.farClippingPlane(), 3), round(f.unnormalizedNearClippingPlane(), 3))
f.setCameraScale(2.0)
print(round(f.unnormalizedNearClippingPlane(), 3), round(f.unnormalizedFarClippingPlane(), 3))
f.setNearFarClippingPlanes(0.1, 1000.0)
print(round(f.nearClippingPlane(), 3), round(f.farClippingPlane(), 3))
print(f.isClippingPlanes(), f.setClippingPlanes(False) is None, f.isClippingPlanes())
f.setClippingPlanes(True)
print(f.isDisplayFilmGate(), f.setDisplayFilmGate(True) is None, f.isDisplayFilmGate())
f.setDisplayFilmGate(False)
print(f.isDisplayGateMask(), f.setDisplayGateMask(False) is None, f.isDisplayGateMask())
f.setDisplayGateMask(True)
print(f.isOrtho(), round(f.orthoWidth(), 3))
f.setIsOrtho(True, 10.0)
print(f.isOrtho(), round(f.orthoWidth(), 3))
pm = f.projectionMatrix()
print(type(pm).__name__, round(pm[0][0], 4), round(pm[1][1], 4), pm[2][3])
f.setIsOrtho(False)
pm = f.projectionMatrix()
print(round(pm[0][0], 4), round(pm[1][1], 4), pm[2][3])
print(f.postProjectionMatrix().isEquivalent(om.MFloatMatrix()))
f.setFilmRollValue(90.0); f.setFilmTranslateH(1.0); f.setFilmTranslateV(2.0)
rolled = f.postProjectionMatrix()
print(round(rolled[0][0], 4), round(rolled[0][1], 4), round(rolled[3][0], 4))
f.setFilmRollValue(0); f.setFilmTranslateH(0); f.setFilmTranslateV(0)
f.setPreScale(2.0); f.setPostScale(3.0)
print(round(f.preScale(), 3), round(f.postScale(), 3), f.postProjectionMatrix()[0][0])
f.setPreScale(1.0); f.setPostScale(1.0)
print(f.filmRollOrder())
f.setFilmRollOrder(1); print(f.filmRollOrder())
f.setFStop(4.0); f.setFocusDistance(100.0); f.setNearFocusDistance(90.0); f.setFarFocusDistance(120.0)
print(round(f.fStop(), 3), round(f.focusDistance(), 3), round(f.nearFocusDistance(), 3), round(f.farFocusDistance(), 3))
f.computeDepthOfField()
print(round(f.nearFocusDistance(), 3), round(f.farFocusDistance(), 3))
f.setDepthOfField(True); f.setMotionBlur(True); f.setShutterAngle(200.0)
print(f.isDepthOfField(), f.isMotionBlur(), round(f.shutterAngle(), 3))
f.setTumblePivot(om.MPoint(1, 2, 3))
print(f.tumblePivot())
print(f.usePivotAsLocalSpace(), f.setUsePivotAsLocalSpace(True) is None, f.usePivotAsLocalSpace())
print(f.setStereo(True) is None, f.isStereo(), f.setParallelView(True) is None, f.isParallelView(), f.setEyeOffset(1.0) is None, f.eyeOffset())
"#,
        &[
            "0.5 500.0 0.5",
            "1.0 1000.0",
            "0.1 1000.0",
            "True True False",
            "False True True",
            "True True False",
            "False 30.0",
            "True 10.286",
            "MFloatMatrix 0.1944 0.2917 0.0",
            "1.9444 2.9167 -1.0",
            "True",
            "0.0 1.0 1.0",
            "2.0 3.0 6.0",
            "0",
            "1",
            "4.0 100.0 90.0 120.0",
            "92.59 108.7",
            "True True 200.0",
            "(1, 2, 3, 1)",
            "False True True",
            "True False True False True 0.0",
        ],
    );
}

#[test]
fn python_api_mfncamera_members() {
    aztek_init();
    fresh();
    a_camera_is_a_dag_node();
    fresh();
    position_and_aim();
    fresh();
    film_back_and_frustums();
    fresh();
    clipping_projection_and_depth_of_field();
}
