//! maya.OpenMaya.MTesselationParams: its constants, constructors and fitting settings.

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

fn tesselation() {
    expect("import maya.OpenMaya as om\nimport maya.api.OpenMaya as om2", &[]);
    expect(
        r#"
P = om.MTesselationParams
doc = "setFormatType setOutputType setTriangleCount setStdChordHeightRatio setStdFractionalTolerance setStdMinEdgeLength setSubdivisionFlag setFitTolerance setChordHeightRatio setMinEdgeLength setMaxEdgeLength setMaxNumberPolys setMaxSubdivisionLevel setMinScreenSize setWorldspaceToScreenTransform setMaxUVRectangleSize setRelativeFitTolerance setEdgeSmoothFactor set3DDelta setUIsoparmType setVIsoparmType setUNumber setVNumber setBoundingBoxDiagonal setUDistanceFraction setVDistanceFraction className".split()
print(all(hasattr(P, n) for n in doc), [n for n in doc if not hasattr(P, n)])
print(P.kTriangleCountFormat, P.kStandardFitFormat, P.kGeneralFormat)
print(P.kTriangles, P.kQuads)
print(P.kSurface3DDistance, P.kSurface3DEquiSpaced, P.kSurfaceEquiSpaced, P.kSpanEquiSpaced)
print([getattr(P, n) for n in ("kUseFractionalTolerance", "kUseChordHeightRatio", "kUseMinEdgeLength", "kUseMaxEdgeLength", "kUseMaxNumberPolys", "kUseMaxSubdivisionLevel", "kUseMinScreenSize", "kUseMaxUVRectangleSize", "kUseTriangleEdgeSwapping", "kUseRelativeTolerance", "kUseEdgeSmooth", "kLastFlag")])
print(P.className(), type(P.fsDefaultTesselationParams) is P)

t = P()
print(type(t).__module__, type(t).__name__)
print(t.setFormatType(P.kGeneralFormat), t.setOutputType(P.kQuads))
print(t.setTriangleCount(1200), t.setStdChordHeightRatio(0.01), t.setStdFractionalTolerance(0.002), t.setStdMinEdgeLength(0.05))
print(t.setSubdivisionFlag(P.kUseChordHeightRatio, True), t.setSubdivisionFlag(P.kUseMaxNumberPolys, False))
print(t.setFitTolerance(0.001), t.setChordHeightRatio(0.02), t.setMinEdgeLength(0.03), t.setMaxEdgeLength(2.5))
print(t.setMaxNumberPolys(900), t.setMaxSubdivisionLevel(7.0), t.setMinScreenSize(2.0, 3.0), t.setMaxUVRectangleSize(0.25, 0.5))
print(t.setRelativeFitTolerance(0.004), t.setEdgeSmoothFactor(0.6), t.set3DDelta(0.0001))
print(t.setUIsoparmType(P.kSurfaceEquiSpaced), t.setVIsoparmType(P.kSpanEquiSpaced), t.setUNumber(9), t.setVNumber(11))
print(t.setBoundingBoxDiagonal(14.0), t.setUDistanceFraction(0.4), t.setVDistanceFraction(0.6))

m = om.MMatrix()
m.setElement(0, 3, 2.0)
print(t.setWorldspaceToScreenTransform(m))

other = P(P.kTriangleCountFormat, P.kTriangles)
print(other.assign(t))
try:
    other.assign("not params")
except TypeError as e:
    print("TypeError", str(e))
print(P(P.kGeneralFormat).kGeneralFormat)
"#,
        &[
            "True []",
            "0 1 2",
            "0 1",
            "0 1 2 3",
            "[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]",
            "MTesselationParams True",
            "aztek.OpenAztek MTesselationParams",
            "None None",
            "None None None None",
            "None None",
            "None None None None",
            "None None None None",
            "None None None",
            "None None None None",
            "None None None",
            "None",
            "None",
            "TypeError assign needs MTesselationParams",
            "2",
        ],
    );
    expect("print(om2.MTesselationParams if hasattr(om2, 'MTesselationParams') else 'absent')", &["absent"]);
}

#[test]
fn python_api_mtesselationparams() {
    aztek_init();
    tesselation();
}
